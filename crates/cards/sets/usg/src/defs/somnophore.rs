use crate::ids::SOMNOPHORE;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Somnophore: Flying
// Whenever this creature deals damage to a player, tap target creature that player controls. That creature doesn't untap during its controller's untap step for as long as this creature remains on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SOMNOPHORE, "Somnophore", "{2}{U}{U}", &["Illusion"], 2, 2)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::triggered(Trigger::deals_damage(ObjectFilter::attached_self(), None, DamageRecipient::Player(Who::Any)), vec![TargetSpec::object(ObjectFilter::creature().controlled_by(ControllerFilter::TriggeringPlayer))], Effect::seq(vec![Effect::Tap(Objects::Target(0)), Effect::doesnt_untap_for_as_long_as(Objects::Target(0), Objects::This, ObjectFilter::permanent())])).with_text("Whenever this creature deals damage to a player, tap target creature that player controls. That creature doesn't untap during its controller's untap step for as long as this creature remains on the battlefield."))
}
