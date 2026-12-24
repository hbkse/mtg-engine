use crate::helpers::{creatures_you_control, mana};
use crate::ids::K_9_MARK_I;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// K-9, Mark I: Negative — As long as K-9 is untapped, other legendary creatures you control have ward {1}.
// Affirmative — {1}{U}, {T}: Target legendary creature can't be blocked this turn.
// Doctor's companion (You can have two commanders if the other is the Doctor.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(K_9_MARK_I, "K-9, Mark I", "{U}", &["Robot", "Dog"], 1, 1)
        .legendary()
        .also_type(CardType::Artifact)
        .with_ability(Ability::as_long_as(
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().tapped(false),
            },
            StaticAbility::GrantAbility {
                filter: creatures_you_control()
                    .supertype(Supertype::Legendary)
                    .other(),
                ability: Box::new(Ability::ward("{1}", 0)),
            },
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{U}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::creature().supertype(Supertype::Legendary),
                )],
                Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
            )
            .with_text(
                "Affirmative — {1}{U}, {T}: Target legendary creature can't be blocked this turn.",
            ),
        )
        .with_keywords(&[Keyword::DoctorsCompanion])
}
