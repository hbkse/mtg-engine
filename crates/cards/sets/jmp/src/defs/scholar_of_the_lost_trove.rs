use crate::ids::SCHOLAR_OF_THE_LOST_TROVE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Scholar of the Lost Trove: Flying
// When this creature enters, you may cast target instant, sorcery, or artifact card from your graveyard without paying its mana cost. If an instant or sorcery spell cast this way would be put into your graveyard, exile it instead.
pub fn card() -> CardDefinition {
    let cast = || Effect::may_cast(Objects::Target(0), true);
    CardDefinition::creature(SCHOLAR_OF_THE_LOST_TROVE, "Scholar of the Lost Trove", "{5}{U}{U}", &["Sphinx"], 5, 5)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard().you_own().any_type(&[
                        CardType::Instant,
                        CardType::Sorcery,
                        CardType::Artifact,
                    ]),
                )],
                Effect::if_else(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::in_zone(FilterZone::Any)
                            .any_type(&[CardType::Instant, CardType::Sorcery]),
                    },
                    cast().exiled_instead_of_graveyard(),
                    cast(),
                ),
            )
            .with_text("When this creature enters, you may cast target instant, sorcery, or artifact card from your graveyard without paying its mana cost. If an instant or sorcery spell cast this way would be put into your graveyard, exile it instead."),
        )
}
