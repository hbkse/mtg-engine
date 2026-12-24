use crate::helpers::*;
use crate::ids::SHIMIAN_NIGHT_STALKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shimian Night Stalker: {B}, {T}: All damage that would be dealt to you this turn by target attacking creature is dealt to this creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHIMIAN_NIGHT_STALKER,
        "Shimian Night Stalker",
        "{3}{B}{B}",
        &["Nightstalker"],
        4,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            DamageShield::to(DamageTo::Players(PlayerRef::Controller))
                .from(Objects::Target(0))
                .redirect_to(DamageTo::Each(ObjectFilter::attached_self()))
                .effect(),
        )
        .with_text("{B}, {T}: All damage that would be dealt to you this turn by target attacking creature is dealt to this creature instead."),
    )
}
