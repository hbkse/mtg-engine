use crate::ids::CRYPT_ANGEL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Crypt Angel: Flying, protection from white
// When this creature enters, return target blue or red creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CRYPT_ANGEL, "Crypt Angel", "{4}{B}", &["Angel"], 3, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::ProtectionFrom(
            ObjectFilter::in_zone(FilterZone::Any).color(Color::White),
        ))
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_control()
                        .with_type(CardType::Creature)
                        .any_of(vec![
                            ObjectFilter::card_in_graveyard().color(Color::Blue),
                            ObjectFilter::card_in_graveyard().color(Color::Red),
                        ]),
                )],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("When this creature enters, return target blue or red creature card from your graveyard to your hand."),
        )
}
