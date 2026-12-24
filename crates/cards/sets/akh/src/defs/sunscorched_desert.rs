use crate::ids::SUNSCORCHED_DESERT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Sunscorched Desert: When this land enters, it deals 1 damage to target player or planeswalker.
// {T}: Add {C}.
pub fn card() -> CardDefinition {
    CardDefinition::land(SUNSCORCHED_DESERT, "Sunscorched Desert")
        .with_subtypes(&["Desert"])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::player_or_planeswalker()],
                Effect::damage(1, 0),
            )
            .with_text(
                "When this land enters, it deals 1 damage to target player or planeswalker.",
            ),
        )
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
}
