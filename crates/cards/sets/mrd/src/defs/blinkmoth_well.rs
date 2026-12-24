use crate::helpers::*;
use crate::ids::BLINKMOTH_WELL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Blinkmoth Well: {T}: Add {C}.
// {2}, {T}: Tap target noncreature artifact.
pub fn card() -> CardDefinition {
    CardDefinition::land(BLINKMOTH_WELL, "Blinkmoth Well")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![TargetSpec::object(artifact().not_type(CardType::Creature))],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text("{2}, {T}: Tap target noncreature artifact."),
        )
}
