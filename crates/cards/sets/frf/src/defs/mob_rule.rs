use crate::ids::MOB_RULE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mob Rule: Choose one —
// • Gain control of all creatures with power 4 or greater until end of turn. Untap those creatures. They gain haste until end of turn.
// • Gain control of all creatures with power 3 or less until end of turn. Untap those creatures. They gain haste until end of turn.
pub fn card() -> CardDefinition {
    let steal = |filter: ObjectFilter| {
        Effect::seq(vec![
            Effect::call("remembered", Objects::Matching(filter)),
            Effect::GainControl {
                what: Objects::named("remembered"),
                player: PlayerRef::Controller,
                until_end_of_turn: true,
            },
            Effect::Untap(Objects::named("remembered")),
            Effect::gain_keyword(Objects::named("remembered"), Keyword::Haste),
        ])
    };
    CardDefinition::sorcery(MOB_RULE, "Mob Rule", "{4}{R}{R}").modal(vec![
        (vec![], steal(ObjectFilter::creature().min_power(4))),
        (vec![], steal(ObjectFilter::creature().max_power(3))),
    ])
}
