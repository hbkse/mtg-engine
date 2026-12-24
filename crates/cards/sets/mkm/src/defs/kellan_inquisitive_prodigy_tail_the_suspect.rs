use crate::ids::KELLAN_INQUISITIVE_PRODIGY_TAIL_THE_SUSPECT;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Kellan, Inquisitive Prodigy: Flying, vigilance
// Whenever Kellan attacks, destroy up to one target artifact. If you controlled that permanent, draw a card.
// // Tail the Suspect: Investigate. You may play an additional land this turn. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KELLAN_INQUISITIVE_PRODIGY_TAIL_THE_SUSPECT,
        "Kellan, Inquisitive Prodigy",
        "{2}{G}{U}",
        &["Human", "Faerie", "Detective"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![
                TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Artifact))
                    .optional(),
            ],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                // Judged as the permanent last existed (608.2h): also when it
                // wasn't destroyed.
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::in_zone(FilterZone::Any).you_control(),
                    },
                    Effect::draw(1),
                ),
            ]),
        )
        .with_text("Whenever Kellan attacks, destroy up to one target artifact. If you controlled that permanent, draw a card."),
    )
    .with_adventure(
        CardDefinition::sorcery(
            KELLAN_INQUISITIVE_PRODIGY_TAIL_THE_SUSPECT,
            "Tail the Suspect",
            "{G}{U}",
        )
        .with_subtypes(&["Adventure"])
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::investigate(),
                Effect::this_turn_only(StaticAbility::AdditionalLand),
            ]),
        ),
    )
}
