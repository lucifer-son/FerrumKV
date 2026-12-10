//! Núcleo determinístico do Raft: máquina de estados pura, sem I/O (ADR-0003).

pub mod message;
pub mod node;
pub mod rng;
pub mod types;

pub use message::{
    Action, AppendEntries, AppendEntriesReply, Event, Message, Payload, RequestVote,
    RequestVoteReply,
};
pub use node::{Config, ConfigError, Node};
pub use types::{LogIndex, NodeId, Role, Term};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn term_next_incrementa_e_preserva_ordem() {
        let t = Term(3);
        assert_eq!(t.next(), Term(4));
        assert!(t.next() > t);
    }

    #[test]
    fn tipos_basicos_tem_valor_padrao_zero() {
        assert_eq!(Term::default(), Term(0));
        assert_eq!(LogIndex::default(), LogIndex(0));
    }

    #[test]
    fn display_dos_ids_e_legivel() {
        assert_eq!(NodeId(2).to_string(), "n2");
        assert_eq!(Term(5).to_string(), "t5");
    }

    #[test]
    fn mensagem_de_voto_pode_ser_construida_e_comparada() {
        let m = Message {
            from: NodeId(1),
            to: NodeId(2),
            payload: Payload::RequestVote(RequestVote {
                term: Term(1),
                candidate_id: NodeId(1),
                last_log_index: LogIndex(0),
                last_log_term: Term(0),
            }),
        };
        assert_eq!(m.clone(), m);
        assert_eq!(Role::Follower, Role::Follower);
        assert_ne!(Role::Follower, Role::Leader);
    }
}
