use crate::ids::ETHEREAL_HAZE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::PreventionAmount;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Ethereal Haze: Prevent all damage that would be dealt by creatures this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ETHEREAL_HAZE, "Ethereal Haze", "{W}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![],
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
                combat: None,
                to: None,
                to_player: None,
                from: Some(ObjectFilter::creature()),
                amount: PreventionAmount::All,
                then: None,
            })]),
        )
}
