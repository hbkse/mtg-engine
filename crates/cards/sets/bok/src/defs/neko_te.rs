use crate::helpers::*;
use crate::ids::NEKO_TE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::DamageRecipient;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ForAsLongAs;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Neko-Te: Whenever equipped creature deals damage to a creature, tap that creature. That creature doesn't untap during its controller's untap step for as long as this Equipment remains on the battlefield.
// Whenever equipped creature deals damage to a player, that player loses 1 life.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(NEKO_TE, "Neko-Te", "{3}")
.with_subtypes(&["Equipment"])
.with_ability(Ability::equip("{2}"))
.with_ability(Ability::triggered(Trigger::deals_damage(ObjectFilter::attached(), None, DamageRecipient::Creature), vec![], Effect::seq(vec![Effect::Tap(Objects::Triggering), Effect::ForAsLongAs { condition: ForAsLongAs::SourceRemainsOnBattlefield, effect: Box::new(Effect::restrict(Objects::Triggering, Restriction::DoesntUntap)) }])).with_text("Whenever equipped creature deals damage to a creature, tap that creature. That creature doesn't untap during its controller's untap step for as long as this Equipment remains on the battlefield."))
.with_ability(Ability::triggered(Trigger::deals_damage(ObjectFilter::attached(), None, DamageRecipient::Player(Who::Any)), vec![], lose(1, PlayerRef::Triggering)).with_text("Whenever equipped creature deals damage to a player, that player loses 1 life."))
}
