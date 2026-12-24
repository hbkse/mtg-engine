use crate::helpers::*;
use crate::ids::OLIPHAUNT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Oliphaunt: Trample
// Whenever this creature attacks, another target creature you control gets +2/+0 and gains trample until end of turn.
// Mountaincycling {1} ({1}, Discard this card: Search your library for a Mountain card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(OLIPHAUNT, "Oliphaunt", "{5}{R}", &["Elephant"], 6, 4)
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(creatures_you_control().other())],
            pump_and_grant(0, 2, 0, Keyword::Trample),
        )
        .with_text("Whenever this creature attacks, another target creature you control gets +2/+0 and gains trample until end of turn."),
    )
    .with_ability(Ability::typecycling("Mountain", "{1}"))
}
