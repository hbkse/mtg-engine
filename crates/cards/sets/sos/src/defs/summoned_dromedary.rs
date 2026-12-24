use crate::helpers::*;
use crate::ids::SUMMONED_DROMEDARY;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Summoned Dromedary: Vigilance
// {1}{W}: Return this card from your graveyard to your hand. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SUMMONED_DROMEDARY, "Summoned Dromedary", "{3}{W}", &["Spirit", "Camel"], 4, 3)
        .with_keywords(&[Vigilance])
        .with_ability(
            Ability::Activated(ActivatedAbility {
                from_graveyard: true,
                sorcery_speed: true,
                ..ActivatedAbility::new(vec![mana("{1}{W}")], vec![], Effect::ReturnToHand(Objects::This))
            })
            .with_text("{1}{W}: Return this card from your graveyard to your hand. Activate only as a sorcery."),
        )
}
