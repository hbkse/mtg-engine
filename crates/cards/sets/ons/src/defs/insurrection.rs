use crate::ids::INSURRECTION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Insurrection: Untap all creatures and gain control of them until end of turn. They gain haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INSURRECTION, "Insurrection", "{5}{R}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::call("them", Objects::Matching(ObjectFilter::creature())),
            Effect::Untap(Objects::named("them")),
            Effect::GainControl {
                what: Objects::named("them"),
                player: PlayerRef::Controller,
                until_end_of_turn: true,
            },
            Effect::gain_keyword(Objects::named("them"), Keyword::Haste),
        ]),
    )
}
