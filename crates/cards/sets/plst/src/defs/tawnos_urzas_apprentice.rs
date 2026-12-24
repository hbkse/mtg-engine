use crate::helpers::*;
use crate::ids::TAWNOS_URZAS_APPRENTICE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Tawnos, Urza's Apprentice: Haste
// {U}{R}, {T}: Copy target activated or triggered ability you control from an artifact source. You may choose new targets for the copy. (Mana abilities can't be targeted.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(TAWNOS_URZAS_APPRENTICE, "Tawnos, Urza's Apprentice", "{U}{R}", &["Human", "Artificer"], 1, 3)
        .legendary()
        .with_keywords(&[Keyword::Haste])
        .with_ability(
            Ability::activated(
                vec![mana("{U}{R}"), Cost::Tap],
                vec![TargetSpec::with_filter(
                    TargetFilter::stack_ability(ControllerFilter::You).from_source(
                        ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
                    ),
                )],
                Effect::CopyAbility {
                    target: Objects::Target(0),
                },
            )
            .with_text("{U}{R}, {T}: Copy target activated or triggered ability you control from an artifact source. You may choose new targets for the copy."),
        )
}
