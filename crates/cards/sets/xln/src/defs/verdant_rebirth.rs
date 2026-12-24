use crate::ids::VERDANT_REBIRTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Verdant Rebirth: Until end of turn, target creature gains "When this creature dies, return it to its owner's hand."
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VERDANT_REBIRTH, "Verdant Rebirth", "{1}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::gain_ability(
                Objects::Target(0),
                Ability::when_dies(Effect::ReturnToHand(Objects::This))
                    .with_text("When this creature dies, return it to its owner's hand."),
            ),
            Effect::draw(1),
        ]),
    )
}
