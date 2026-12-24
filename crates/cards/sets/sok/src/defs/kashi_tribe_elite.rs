use crate::helpers::*;
use crate::ids::KASHI_TRIBE_ELITE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::DamageRecipient;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::Supertype;
use mtg_engine_core::target::ObjectFilter;

// Kashi-Tribe Elite: Legendary Snakes you control have shroud. (They can't be the targets of spells or abilities.)
// Whenever this creature deals combat damage to a creature, tap that creature and it doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KASHI_TRIBE_ELITE, "Kashi-Tribe Elite", "{1}{G}{G}", &["Snake", "Warrior"], 2, 3)
.with_ability(Ability::grant(ObjectFilter::permanent().subtype("Snake").supertype(Supertype::Legendary).you_control(), Keyword::Shroud))
.with_ability(Ability::triggered(Trigger::deals_damage(ObjectFilter::attached_self(), Some(true), DamageRecipient::Creature), vec![], tap_and_hold_down()).with_text("Whenever this creature deals combat damage to a creature, tap that creature and it doesn't untap during its controller's next untap step."))
}
