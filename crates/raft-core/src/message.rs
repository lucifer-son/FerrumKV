//! Mensagens trocadas entre nós e os tipos de `Event` e `Action`
//! que formam a fronteira do núcleo determinístico (ADR-0003).

use crate::types::{LogIndex, NodeId, Term};

/// Pedido de voto enviado por um candidato.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestVote {
    pub term: Term,
    pub candidate_id: NodeId,
    pub last_log_index: LogIndex,
    pub last_log_term: Term,
}

/// Resposta a um pedido de voto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestVoteReply {
    pub term: Term,
    pub vote_granted: bool,
}

/// Mensagem de replicação do líder. Na Fase 1 serve só de heartbeat
/// (sem entradas); a Fase 2 acrescenta as entradas e o commit index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppendEntries {
    pub term: Term,
    pub leader_id: NodeId,
}

/// Resposta a um AppendEntries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppendEntriesReply {
    pub term: Term,
    pub success: bool,
}

/// Conteúdo de uma mensagem de rede entre pares.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Payload {
    RequestVote(RequestVote),
    RequestVoteReply(RequestVoteReply),
    AppendEntries(AppendEntries),
    AppendEntriesReply(AppendEntriesReply),
}

/// Mensagem endereçada: quem enviou, quem deve receber e o conteúdo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    pub from: NodeId,
    pub to: NodeId,
    pub payload: Payload,
}

/// Tudo o que o mundo externo pode dizer ao núcleo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// Passou uma unidade de tempo lógico.
    Tick,
    /// Chegou uma mensagem de outro nó.
    Receive(Message),
}

/// Tudo o que o núcleo pode pedir ao mundo externo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Enviar uma mensagem a um par.
    Send(Message),
    /// Gravar `current_term` e `voted_for` de forma durável
    /// antes de qualquer resposta (RF03).
    PersistHardState {
        current_term: Term,
        voted_for: Option<NodeId>,
    },
}
