use crate::ids::TORRENTIAL_GEARHULK;
use mtg_engine_core::ability::{Ability, Keyword::Flash, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Torrential Gearhulk: Flash
// When this creature enters, you may cast target instant card from your graveyard without paying its mana cost. If that spell would be put into your graveyard, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TORRENTIAL_GEARHULK,
        "Torrential Gearhulk",
        "{4}{U}{U}",
        &["Construct"],
        5,
        6,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Instant),
            )],
            Effect::may_cast(Objects::Target(0), true).exiled_instead_of_graveyard(),
        )
        .with_text("When this creature enters, you may cast target instant card from your graveyard without paying its mana cost. If that spell would be put into your graveyard, exile it instead."),
    )
}
