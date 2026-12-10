//! O nó Raft: máquina de estados síncrona e pura (ADR-0003).

use std::collections::HashSet;
use std::fmt;

use crate::message::{Action, Event, Message, Payload, RequestVote};
use crate::rng::Rng;
use crate::types::{LogIndex, NodeId, Role, Term};

/// Configuração estática de um nó. Todos os tempos estão em *ticks*.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// Identificador deste nó.
    pub id: NodeId,
    /// Os demais nós do cluster (sem incluir este).
    pub peers: Vec<NodeId>,
    /// Menor timeout de eleição possível, em ticks.
    pub election_timeout_min: u64,
    /// Maior timeout de eleição possível, em ticks.
    pub election_timeout_max: u64,
    /// Intervalo entre heartbeats do líder, em ticks.
    pub heartbeat_interval: u64,
    /// Semente do gerador pseudoaleatório deste nó.
    pub seed: u64,
}

/// Erros de validação da configuração.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    /// A lista de pares contém o próprio nó.
    SelfInPeers,
    /// A lista de pares tem um nó repetido.
    DuplicatePeer,
    /// `heartbeat_interval` igual a zero.
    ZeroHeartbeat,
    /// `election_timeout_min` maior que `election_timeout_max`.
    InvalidTimeoutRange,
    /// `heartbeat_interval` não é menor que `election_timeout_min`.
    HeartbeatTooLarge,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            ConfigError::SelfInPeers => "a lista de pares contém o próprio nó",
            ConfigError::DuplicatePeer => "a lista de pares tem nós repetidos",
            ConfigError::ZeroHeartbeat => "heartbeat_interval deve ser maior que zero",
            ConfigError::InvalidTimeoutRange => {
                "election_timeout_min deve ser menor ou igual a election_timeout_max"
            }
            ConfigError::HeartbeatTooLarge => {
                "heartbeat_interval deve ser menor que election_timeout_min"
            }
        };
        write!(f, "{msg}")
    }
}

impl std::error::Error for ConfigError {}

impl Config {
    fn validate(&self) -> Result<(), ConfigError> {
        if self.peers.contains(&self.id) {
            return Err(ConfigError::SelfInPeers);
        }
        let mut vistos = HashSet::new();
        for p in &self.peers {
            if !vistos.insert(*p) {
                return Err(ConfigError::DuplicatePeer);
            }
        }
        if self.heartbeat_interval == 0 {
            return Err(ConfigError::ZeroHeartbeat);
        }
        if self.election_timeout_min > self.election_timeout_max {
            return Err(ConfigError::InvalidTimeoutRange);
        }
        if self.heartbeat_interval >= self.election_timeout_min {
            return Err(ConfigError::HeartbeatTooLarge);
        }
        Ok(())
    }
}

/// Um nó do cluster Raft.
#[derive(Debug)]
pub struct Node {
    config: Config,
    role: Role,
    current_term: Term,
    voted_for: Option<NodeId>,
    /// Nós que votaram em mim no termo atual (inclui o voto em mim mesmo).
    votes_received: HashSet<NodeId>,
    /// Ticks desde o último reinício do timer de eleição.
    election_elapsed: u64,
    /// Timeout de eleição sorteado para o ciclo atual.
    election_timeout: u64,
    rng: Rng,
}

impl Node {
    /// Cria um nó como Follower no termo 0.
    pub fn new(config: Config) -> Result<Node, ConfigError> {
        config.validate()?;
        let rng = Rng::new(config.seed);
        let mut node = Node {
            config,
            role: Role::Follower,
            current_term: Term(0),
            voted_for: None,
            votes_received: HashSet::new(),
            election_elapsed: 0,
            election_timeout: 0,
            rng,
        };
        node.reset_election_timer();
        Ok(node)
    }

    /// Zera o contador e sorteia um novo timeout em
    /// `[election_timeout_min, election_timeout_max]`.
    fn reset_election_timer(&mut self) {
        self.election_elapsed = 0;
        self.election_timeout = self.rng.range_inclusive(
            self.config.election_timeout_min,
            self.config.election_timeout_max,
        );
    }

    /// Processa um evento e devolve as ações que o mundo externo deve executar.
    pub fn step(&mut self, event: Event) -> Vec<Action> {
        let mut actions = Vec::new();
        match event {
            Event::Tick => self.on_tick(&mut actions),
            // Tratamento de mensagens recebidas: próximo passo (2.4).
            Event::Receive(_) => {}
        }
        actions
    }

    fn on_tick(&mut self, actions: &mut Vec<Action>) {
        match self.role {
            Role::Follower | Role::Candidate => {
                self.election_elapsed += 1;
                if self.election_elapsed >= self.election_timeout {
                    self.start_election(actions);
                }
            }
            // Heartbeats do líder: passo 2.5.
            Role::Leader => {}
        }
    }

    /// Inicia uma eleição: novo termo, voto em si mesmo e pedidos de voto.
    fn start_election(&mut self, actions: &mut Vec<Action>) {
        self.current_term = self.current_term.next();
        self.role = Role::Candidate;
        self.voted_for = Some(self.config.id);
        self.votes_received.clear();
        self.votes_received.insert(self.config.id);
        self.reset_election_timer();

        // O estado durável vem antes de qualquer mensagem (RF03).
        actions.push(Action::PersistHardState {
            current_term: self.current_term,
            voted_for: self.voted_for,
        });

        let (last_log_index, last_log_term) = self.last_log_info();
        for &peer in &self.config.peers {
            actions.push(Action::Send(Message {
                from: self.config.id,
                to: peer,
                payload: Payload::RequestVote(RequestVote {
                    term: self.current_term,
                    candidate_id: self.config.id,
                    last_log_index,
                    last_log_term,
                }),
            }));
        }
    }

    /// Índice e termo da última entrada do log.
    /// Provisório: ainda não há log (Fase 2 substitui isto).
    fn last_log_info(&self) -> (LogIndex, Term) {
        (LogIndex(0), Term(0))
    }

    pub fn id(&self) -> NodeId {
        self.config.id
    }

    pub fn peers(&self) -> &[NodeId] {
        &self.config.peers
    }

    pub fn role(&self) -> Role {
        self.role
    }

    pub fn current_term(&self) -> Term {
        self.current_term
    }

    pub fn voted_for(&self) -> Option<NodeId> {
        self.voted_for
    }

    pub fn election_elapsed(&self) -> u64 {
        self.election_elapsed
    }

    pub fn election_timeout(&self) -> u64 {
        self.election_timeout
    }

    /// Quantidade de votos recebidos no termo atual (inclui o próprio).
    pub fn votes(&self) -> usize {
        self.votes_received.len()
    }

    /// Número de nós do cluster, contando este.
    pub fn cluster_size(&self) -> usize {
        self.config.peers.len() + 1
    }

    /// Votos necessários para formar maioria: ⌊N/2⌋ + 1.
    pub fn quorum(&self) -> usize {
        self.cluster_size() / 2 + 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(id: u64, peers: &[u64]) -> Config {
        Config {
            id: NodeId(id),
            peers: peers.iter().map(|&p| NodeId(p)).collect(),
            election_timeout_min: 10,
            election_timeout_max: 20,
            heartbeat_interval: 3,
            seed: 42,
        }
    }

    #[test]
    fn estado_inicial_e_follower_no_termo_zero() {
        let n = Node::new(config(1, &[2, 3])).unwrap();
        assert_eq!(n.role(), Role::Follower);
        assert_eq!(n.current_term(), Term(0));
        assert_eq!(n.voted_for(), None);
        assert_eq!(n.election_elapsed(), 0);
        assert_eq!(n.id(), NodeId(1));
        assert_eq!(n.peers(), &[NodeId(2), NodeId(3)]);
    }

    #[test]
    fn timeout_inicial_esta_dentro_do_intervalo() {
        let n = Node::new(config(1, &[2, 3])).unwrap();
        assert!((10..=20).contains(&n.election_timeout()));
    }

    #[test]
    fn mesma_semente_gera_mesmo_timeout() {
        let a = Node::new(config(1, &[2, 3])).unwrap();
        let b = Node::new(config(1, &[2, 3])).unwrap();
        assert_eq!(a.election_timeout(), b.election_timeout());
    }

    #[test]
    fn quorum_de_3_e_5_nos() {
        assert_eq!(Node::new(config(1, &[2, 3])).unwrap().quorum(), 2);
        assert_eq!(Node::new(config(1, &[2, 3, 4, 5])).unwrap().quorum(), 3);
    }

    #[test]
    fn config_invalida_e_rejeitada() {
        assert_eq!(
            Node::new(config(1, &[1, 2])).unwrap_err(),
            ConfigError::SelfInPeers
        );
        assert_eq!(
            Node::new(config(1, &[2, 2])).unwrap_err(),
            ConfigError::DuplicatePeer
        );

        let mut c = config(1, &[2, 3]);
        c.heartbeat_interval = 0;
        assert_eq!(Node::new(c).unwrap_err(), ConfigError::ZeroHeartbeat);

        let mut c = config(1, &[2, 3]);
        c.election_timeout_min = 30;
        assert_eq!(Node::new(c).unwrap_err(), ConfigError::InvalidTimeoutRange);

        let mut c = config(1, &[2, 3]);
        c.heartbeat_interval = 10;
        assert_eq!(Node::new(c).unwrap_err(), ConfigError::HeartbeatTooLarge);
    }

    /// Dá ticks até o timeout sorteado e devolve as ações do último tick.
    fn ticks_ate_timeout(n: &mut Node) -> Vec<Action> {
        let mut ultimas = Vec::new();
        for _ in 0..n.election_timeout() {
            ultimas = n.step(Event::Tick);
        }
        ultimas
    }

    fn pedido(de: u64, para: u64, termo: u64) -> Action {
        Action::Send(Message {
            from: NodeId(de),
            to: NodeId(para),
            payload: Payload::RequestVote(RequestVote {
                term: Term(termo),
                candidate_id: NodeId(de),
                last_log_index: LogIndex(0),
                last_log_term: Term(0),
            }),
        })
    }

    #[test]
    fn follower_antes_do_timeout_nao_faz_nada() {
        let mut n = Node::new(config(1, &[2, 3])).unwrap();
        let limite = n.election_timeout() - 1;
        for _ in 0..limite {
            assert!(n.step(Event::Tick).is_empty());
        }
        assert_eq!(n.role(), Role::Follower);
        assert_eq!(n.current_term(), Term(0));
        assert_eq!(n.election_elapsed(), limite);
    }

    #[test]
    fn timeout_inicia_eleicao() {
        let mut n = Node::new(config(1, &[2, 3])).unwrap();
        let acoes = ticks_ate_timeout(&mut n);

        assert_eq!(n.role(), Role::Candidate);
        assert_eq!(n.current_term(), Term(1));
        assert_eq!(n.voted_for(), Some(NodeId(1)));
        assert_eq!(n.votes(), 1);
        assert_eq!(n.election_elapsed(), 0);

        assert_eq!(
            acoes,
            vec![
                Action::PersistHardState {
                    current_term: Term(1),
                    voted_for: Some(NodeId(1)),
                },
                pedido(1, 2, 1),
                pedido(1, 3, 1),
            ]
        );
    }

    #[test]
    fn candidato_sem_maioria_tenta_de_novo_com_termo_maior() {
        let mut n = Node::new(config(1, &[2, 3])).unwrap();
        ticks_ate_timeout(&mut n);
        let acoes = ticks_ate_timeout(&mut n);

        assert_eq!(n.role(), Role::Candidate);
        assert_eq!(n.current_term(), Term(2));
        assert_eq!(n.votes(), 1);
        assert_eq!(acoes.len(), 3);
        assert_eq!(acoes[1], pedido(1, 2, 2));
    }

    #[test]
    fn timer_sorteado_apos_eleicao_continua_no_intervalo() {
        let mut n = Node::new(config(1, &[2, 3])).unwrap();
        for _ in 0..20 {
            ticks_ate_timeout(&mut n);
            assert!((10..=20).contains(&n.election_timeout()));
        }
    }

    #[test]
    fn mesma_config_gera_mesmas_acoes() {
        let mut a = Node::new(config(1, &[2, 3])).unwrap();
        let mut b = Node::new(config(1, &[2, 3])).unwrap();
        for _ in 0..50 {
            assert_eq!(a.step(Event::Tick), b.step(Event::Tick));
        }
    }
}
