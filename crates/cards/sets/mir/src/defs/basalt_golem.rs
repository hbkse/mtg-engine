use crate::ids::BASALT_GOLEM;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, That};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Basalt Golem: This creature can't be blocked by artifact creatures.
// Whenever this creature becomes blocked by a creature, that creature's controller sacrifices it at end of combat. If the player does, they create a 0/2 colorless Wall artifact creature token with defender.
pub fn card() -> CardDefinition {
    // Scryfall has no token card for it.
    CardDefinition::creature(BASALT_GOLEM, "Basalt Golem", "{5}", &["Golem"], 2, 4)
        .also_type(CardType::Artifact)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().with(
                mtg_engine_core::target::Predicate::Type(vec![CardType::Artifact]),
            )),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::BecomesBlocked {
                    what: ObjectFilter::attached_self(),
                    each_creature: true,
                    by: None,
                },
                vec![],
                Effect::delayed(
                    DelayedAt::EndOfCombat,
                    Effect::seq(vec![
                        Effect::its_controller_sacrifices(Objects::Triggering).named("sacrificed"),
                        Effect::when(
                            Condition::Matches {
                                what: Objects::named("sacrificed"),
                                filter: ObjectFilter::in_zone(
                                    mtg_engine_core::target::FilterZone::Any,
                                ),
                            },
                            Effect::create_tokens_for(
                                PlayerRef::ControllerOf(That::Triggering),
                                CardDefinition::creature_token("Wall", &[], &["Wall"], 0, 2)
                                    .also_type(CardType::Artifact)
                                    .with_keywords(&[Keyword::Defender]),
                                Amount::Fixed(1),
                            ),
                        ),
                    ]),
                ),
            )
            .with_text("Whenever this creature becomes blocked by a creature, that creature's controller sacrifices it at end of combat. If the player does, they create a 0/2 colorless Wall artifact creature token with defender."),
        )
}
