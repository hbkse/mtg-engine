use crate::ids::JACES_MINDSEEKER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Jace's Mindseeker: Flying
// When this creature enters, target opponent mills five cards. You may cast an instant or sorcery spell from among them without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JACES_MINDSEEKER,
        "Jace's Mindseeker",
        "{4}{U}{U}",
        &["Fish", "Illusion"],
        4,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(5),
                }.named("milled"),
                // Rule 608.2g: cast while this resolves.
                Effect::CastAnyNumber {
                    what: Objects::Matching(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .any_type(&[CardType::Instant, CardType::Sorcery])
                            .among(Objects::named("milled")),
                    ),
                    free: true,
                    play_lands: false,
                    spells: None,
                    max_total_mana_value: None,
                    exiled_instead_of_graveyard: false,
                    max: Some(1),
                },
            ]),
        )
        .with_text("When this creature enters, target opponent mills five cards. You may cast an instant or sorcery spell from among them without paying its mana cost."),
    )
}
