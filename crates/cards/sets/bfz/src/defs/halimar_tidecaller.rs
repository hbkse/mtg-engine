use crate::ids::HALIMAR_TIDECALLER;
use mtg_engine_core::ability::{Ability, Keyword, KeywordAbility, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Halimar Tidecaller: When this creature enters, you may return target card with awaken from your graveyard to your hand.
// Land creatures you control have flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HALIMAR_TIDECALLER, "Halimar Tidecaller", "{2}{U}", &["Human", "Wizard", "Ally"], 2, 3)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_control()
                        .with(Predicate::WithKeywordAbility(KeywordAbility::Awaken)),
                )],
                Effect::Optional {
                    effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
                },
            )
            .with_text("When this creature enters, you may return target card with awaken from your graveyard to your hand."),
        )
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::creature()
                .with(Predicate::Type(vec![CardType::Land]))
                .you_control(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        }))
}
