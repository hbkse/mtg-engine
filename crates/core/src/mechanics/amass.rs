//! Amass (keyword action 701.47): an Army token if the player has none,
//! then +1/+1 counters on an Army they choose, which becomes the amassed
//! subtype; a sequence of existing effects. Rule 701.47c: "the amassed
//! Army" is the chosen creature, its result (`Objects::named`) for the
//! instructions that follow. Rule 701.47d: every amass names its subtype.

use crate::card::{CardDefinition, OracleId};
use crate::effect::{
    Aggregate, Amount, CharacteristicChanges, Condition, Effect, Objects, PlayerRef,
};
use crate::object::CounterKind;
use crate::registry;
use crate::target::ObjectFilter;

/// The Goblin Army token's oracle id (`cards::token_ids::GOBLIN_ARMY`; the
/// test suite checks they agree). Its definition is with the other tokens,
/// in the cards crate.
pub const GOBLIN_ARMY: OracleId = OracleId::from_static("50592393-8998-4929-b6fb-eaaa6294d0a9");

/// The Orc Army token's oracle id (`cards::token_ids::ORC_ARMY`; the test
/// suite checks they agree).
pub const ORC_ARMY: OracleId = OracleId::from_static("620159f8-eb7f-4756-a136-8ad9728adbad");

/// The Zombie Army token's oracle id (`cards::token_ids::ZOMBIE_ARMY`; the
/// test suite checks they agree).
pub const ZOMBIE_ARMY: OracleId = OracleId::from_static("8bf1137a-163c-446f-8d34-168a7705df4e");

/// The Sliver Army token's oracle id (`cards::token_ids::SLIVER_ARMY`; the
/// test suite checks they agree).
pub const SLIVER_ARMY: OracleId = OracleId::from_static("5118bcdd-9f89-4a19-b18a-2257b3b0be0d");

/// The "0/0 black [subtype] Army creature token" rule 701.47a creates, by
/// subtype: the defined token of that name. Panics for a subtype whose
/// Army token isn't defined yet (add its constant here and the token to the
/// cards crate).
fn army_token(subtype: &str) -> CardDefinition {
    let id = match subtype {
        "Goblin" => GOBLIN_ARMY,
        "Orc" => ORC_ARMY,
        "Sliver" => SLIVER_ARMY,
        "Zombie" => ZOMBIE_ARMY,
        other => panic!("no {other} Army token is defined (rule 701.47a)"),
    };
    registry::token(&id).expect("the Army token (a compiled token)")
}

impl Effect {
    /// "[Player] amasses [subtype] N" (rule 701.47a): "If you don't control
    /// an Army creature, create a 0/0 black [subtype] Army creature token.
    /// Choose an Army creature you control. Put N +1/+1 counters on that
    /// creature. If it isn't a [subtype], it becomes a [subtype] in addition
    /// to its other types." N is computed as it resolves (608.2h); the
    /// chosen Army is its result (`Objects::named`, 701.47c), whether or
    /// not it got counters.
    pub fn amass(player: PlayerRef, subtype: &str, n: Amount) -> Effect {
        let armies = ObjectFilter::creature()
            .subtype("Army")
            .controlled_by_that_player();
        Effect::ForEachPlayer {
            players: player,
            effect: Box::new(Effect::seq(vec![
                Effect::when(
                    Condition::Not(Box::new(Condition::AmountAtLeast {
                        amount: Amount::Aggregate {
                            over: Objects::Matching(armies.clone()),
                            what: Aggregate::Count,
                        },
                        n: 1,
                    })),
                    Effect::CreateTokens {
                        player: PlayerRef::ThatPlayer,
                        token: Box::new(army_token(subtype)),
                        count: Amount::Fixed(1),
                        tapped: false,
                        counters: vec![],
                        attached_to: None,
                    },
                ),
                Effect::ChooseObjects {
                    chooser: PlayerRef::ThatPlayer,
                    filter: armies,
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }
                .named("chosen"),
                Effect::PutCounters {
                    on: Objects::named("chosen"),
                    counter: CounterKind::PlusOnePlusOne,
                    count: n,
                },
                Effect::when(
                    Condition::Not(Box::new(Condition::Matches {
                        what: Objects::named("chosen"),
                        filter: ObjectFilter::permanent().subtype(subtype),
                    })),
                    Effect::Continuous {
                        what: Objects::named("chosen"),
                        kind: crate::state::ContinuousEffectKind::Characteristics(
                            CharacteristicChanges {
                                add_subtypes: vec![subtype.to_string()],
                                ..Default::default()
                            },
                        ),
                        until_end_of_turn: false,
                    },
                ),
            ])),
        }
    }

    /// "Amass [subtype] N" by the controller (rule 701.47a).
    pub fn amass_you(subtype: &str, n: i32) -> Effect {
        Effect::amass(PlayerRef::Controller, subtype, Amount::Fixed(n))
    }
}
