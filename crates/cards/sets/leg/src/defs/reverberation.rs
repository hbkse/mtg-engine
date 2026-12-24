use crate::ids::REVERBERATION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{DamageShield, DamageTo, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Reverberation: All damage that would be dealt this turn by target sorcery spell is dealt to that spell's controller instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REVERBERATION, "Reverberation", "{2}{U}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().with_type(CardType::Sorcery),
        )],
        DamageShield::dealt_by(Objects::Target(0))
            .redirect_to(DamageTo::Players(PlayerRef::ControllerOfTarget(0)))
            .effect(),
    )
}
