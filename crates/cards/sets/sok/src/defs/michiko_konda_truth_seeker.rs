use crate::ids::MICHIKO_KONDA_TRUTH_SEEKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::DamageRecipient;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::That;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Michiko Konda, Truth Seeker: Whenever a source an opponent controls deals damage to you, that player sacrifices a permanent of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MICHIKO_KONDA_TRUTH_SEEKER, "Michiko Konda, Truth Seeker", "{3}{W}", &["Human", "Advisor"], 2, 2)
.legendary()
.with_ability(Ability::triggered(Trigger::deals_damage(ObjectFilter::in_zone(FilterZone::Any).opponent_controls(), None, DamageRecipient::Player(Who::You)), vec![], Effect::PlayerSacrifices { player: PlayerRef::ControllerOf(That::Triggering), filter: ObjectFilter::permanent(), count: Amount::Fixed(1) }).with_text("Whenever a source an opponent controls deals damage to you, that player sacrifices a permanent of their choice."))
}
