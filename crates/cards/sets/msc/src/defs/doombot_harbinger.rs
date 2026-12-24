use crate::helpers::*;
use crate::ids::DOOMBOT_HARBINGER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Doombot Harbinger: Flying
// When this creature enters, you may mill four cards. (You may put the top four cards of your library into your graveyard.)
// When this creature dies, you may exile this card. When you do, return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOOMBOT_HARBINGER,
        "Doombot Harbinger",
        "{2}{B}",
        &["Robot", "Villain"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(4),
            }),
        })
        .with_text("When this creature enters, you may mill four cards."),
    )
    .with_ability(
        Ability::when_dies(Effect::Optional {
            effect: Box::new(Effect::seq(vec![
                Effect::exile(Objects::This).named("exiled"),
                // Rule 603.12: "when you do": only if it was exiled.
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("exiled"),
                        filter: ObjectFilter::card_in_exile(),
                    },
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::object(creature_card_in_your_graveyard())],
                        effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
                    },
                ),
            ])),
        })
        .with_text("When this creature dies, you may exile this card. When you do, return target creature card from your graveyard to your hand."),
    )
}
