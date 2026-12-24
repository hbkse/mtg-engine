use crate::helpers::*;
use crate::ids::PROMISE_OF_LOYALTY;
use mtg_engine_core::ability::{Restriction, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Promise of Loyalty: Each player puts a vow counter on a creature they control and sacrifices the rest. Each of those creatures can't attack you or planeswalkers you control for as long as it has a vow counter on it.
pub fn card() -> CardDefinition {
    let kept = || Objects::named("kept");
    CardDefinition::sorcery(PROMISE_OF_LOYALTY, "Promise of Loyalty", "{4}{W}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 101.4: each player chooses in turn order, then it all
            // happens at once.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::ChooseObjects {
                    chooser: PlayerRef::ThatPlayer,
                    filter: ObjectFilter::creature().controlled_by_that_player(),
                    count: Amount::Fixed(1),
                    add_to_chosen: true,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }),
            }
            .named("kept"),
            put_counters(kept(), named("vow"), 1),
            Effect::sacrifice_by(
                Objects::Matching(ObjectFilter::creature().other_than(kept())),
                PlayerRef::EachPlayer,
            ),
            // Rule 611.2b: each one, whoever controls it, for as long as it
            // has a vow counter.
            Effect::ForEachObject {
                what: kept(),
                effect: Box::new(Effect::ForAsLongAs {
                    condition: ForAsLongAs::Matches {
                        what: Objects::Affected,
                        filter: ObjectFilter::permanent().with_counter(named("vow")),
                    },
                    effect: Box::new(Effect::restrict(
                        Objects::Affected,
                        Restriction::cant_attack_player_or_planeswalkers(Who::You),
                    )),
                }),
            },
        ]),
    )
}
