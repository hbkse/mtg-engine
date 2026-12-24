use crate::ids::RETURNED_PASTCALLER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Returned Pastcaller: Flying
// When this creature enters, return target Spirit, instant, or sorcery card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RETURNED_PASTCALLER, "Returned Pastcaller", "{3}{R}{R/W}{W}", &["Spirit", "Cleric"], 4, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard().you_own().any_of(vec![
                        ObjectFilter::card_in_graveyard().subtype("Spirit"),
                        ObjectFilter::card_in_graveyard()
                            .any_type(&[CardType::Instant, CardType::Sorcery]),
                    ]),
                )],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("When this creature enters, return target Spirit, instant, or sorcery card from your graveyard to your hand."),
        )
}
