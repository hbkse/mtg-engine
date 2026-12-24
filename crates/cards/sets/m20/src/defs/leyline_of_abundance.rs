use crate::helpers::*;
use crate::ids::LEYLINE_OF_ABUNDANCE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType;

// Leyline of Abundance: If this card is in your opening hand, you may begin the game with it on the battlefield.
// Whenever you tap a creature for mana, add an additional {G}.
// {6}{G}{G}: Put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LEYLINE_OF_ABUNDANCE, "Leyline of Abundance", "{2}{G}{G}")
        .with_ability(Ability::Static(
            StaticAbility::may_begin_game_on_battlefield(),
        ))
        // Rule 605.1b: a triggered mana ability, resolving at once.
        .with_ability(
            Ability::triggered(
                Trigger::TappedForMana(creatures_you_control()),
                vec![],
                Effect::produce(ManaProduce::Fixed(vec![ManaType::Green])),
            )
            .with_text("Whenever you tap a creature for mana, add an additional {G}."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{6}{G}{G}")],
                vec![],
                plus_one_counter(Objects::Matching(creatures_you_control())),
            )
            .with_text("{6}{G}{G}: Put a +1/+1 counter on each creature you control."),
        )
}
