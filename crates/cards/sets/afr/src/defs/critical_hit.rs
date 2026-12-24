use crate::ids::CRITICAL_HIT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Critical Hit: Target creature gains double strike until end of turn.
// When you roll a natural 20, return this card from your graveyard to your hand. (A natural 20 is a roll that displays 20 on the die.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(CRITICAL_HIT, "Critical Hit", "{1}{R}")
        .spell(
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::DoubleStrike),
        )
        // Rules 706.2 / 113.6.
        .with_ability(
            Ability::triggered_from_graveyard(
                Trigger::rolls_natural(Who::You, 20),
                None,
                vec![],
                Effect::ReturnToHand(Objects::This),
            )
            .with_text(
                "When you roll a natural 20, return this card from your graveyard to your hand.",
            ),
        )
}
