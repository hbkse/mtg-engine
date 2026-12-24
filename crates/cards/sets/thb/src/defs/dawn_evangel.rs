use crate::helpers::*;
use crate::ids::DAWN_EVANGEL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dawn Evangel: Whenever a creature dies, if an Aura you controlled was attached to it, return target creature card with mana value 2 or less from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DAWN_EVANGEL, "Dawn Evangel", "{2}{W}", &["Human", "Cleric"], 2, 3)
        .also_type(CardType::Enchantment)
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature().has_attached(
                    ObjectFilter::permanent().subtype("Aura").you_control(),
                )),
                vec![TargetSpec::object(
                    creature_card_in_your_graveyard().max_mana_value(2),
                )],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("Whenever a creature dies, if an Aura you controlled was attached to it, return target creature card with mana value 2 or less from your graveyard to your hand."),
        )
}
