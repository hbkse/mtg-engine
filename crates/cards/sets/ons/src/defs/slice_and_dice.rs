use crate::helpers::*;
use crate::ids::SLICE_AND_DICE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Slice and Dice: Slice and Dice deals 4 damage to each creature.
// Cycling {2}{R} ({2}{R}, Discard this card: Draw a card.)
// When you cycle this card, you may have it deal 1 damage to each creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SLICE_AND_DICE, "Slice and Dice", "{4}{R}{R}")
        .spell(
            vec![],
            Effect::damage(4, DamageTo::Each(ObjectFilter::creature())),
        )
        .with_ability(Ability::cycling("{2}{R}"))
        .with_ability(
            Ability::triggered(
                Trigger::CycleThis,
                vec![],
                may(Effect::damage(1, DamageTo::Each(ObjectFilter::creature()))),
            )
            .with_text("When you cycle this card, you may have it deal 1 damage to each creature."),
        )
}
