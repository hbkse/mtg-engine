use crate::helpers::*;
use crate::ids::GAZE_OF_JUSTICE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Gaze of Justice: As an additional cost to cast this spell, tap three untapped white creatures you control.
// Exile target creature.
// Flashback {5}{W} (You may cast this card from your graveyard for its flashback cost and any additional costs. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GAZE_OF_JUSTICE, "Gaze of Justice", "{W}")
        .with_ability(Ability::AdditionalCost(Cost::tap_matching(
            creatures_you_control().color(Color::White).tapped(false),
            3,
        )))
        .with_ability(Ability::flashback("{5}{W}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::exile(Objects::Target(0)),
        )
}
