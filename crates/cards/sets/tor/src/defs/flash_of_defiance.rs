use crate::ids::FLASH_OF_DEFIANCE;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Flash of Defiance: Green creatures and white creatures can't block this turn.
// Flashback—{1}{R}, Pay 3 life. (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FLASH_OF_DEFIANCE, "Flash of Defiance", "{1}{R}")
        // Rule 611.2c: every such creature this turn, later ones too.
        .spell(
            vec![],
            Effect::this_turn_only(StaticAbility::Restriction {
                filter: ObjectFilter::creature()
                    .with(Predicate::Color(vec![Color::Green, Color::White])),
                restriction: Restriction::CantBlock,
            }),
        )
        .with_ability(Ability::flashback("{1}{R}"))
        .with_ability(Ability::FlashbackAdditionalCost(Cost::PayLife(3)))
}
