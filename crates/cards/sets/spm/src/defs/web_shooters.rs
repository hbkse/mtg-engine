use crate::ids::WEB_SHOOTERS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Web-Shooters: Equipped creature gets +1/+1 and has reach and "Whenever this creature attacks, tap target creature an opponent controls."
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(WEB_SHOOTERS, "Web-Shooters", "{1}{W}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Reach))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::triggered(
                    Trigger::this_attacks(),
                    vec![TargetSpec::creature().opponent_controls()],
                    Effect::Tap(Objects::Target(0)),
                )
                .with_text(
                    "Whenever this creature attacks, tap target creature an opponent controls.",
                ),
            ),
        }))
}
