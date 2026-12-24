use crate::helpers::*;
use crate::ids::THE_TRICKSTER_GODS_HEIST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, SharedQuality, TargetSpec, Together};

// The Trickster-God's Heist: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — You may exchange control of two target creatures.
// II — You may exchange control of two target nonbasic, noncreature permanents that share a card type.
// III — Target player loses 3 life and you gain 3 life.
pub fn card() -> CardDefinition {
    let nonbasic_noncreature = || {
        ObjectFilter::permanent()
            .not_supertype(Supertype::Basic)
            .not_type(CardType::Creature)
    };
    CardDefinition::saga(
        THE_TRICKSTER_GODS_HEIST,
        "The Trickster-God's Heist",
        "{2}{U}{B}",
    )
    .with_ability(
        Ability::chapter(
            &[1],
            vec![
                TargetSpec::creature(),
                TargetSpec::object(ObjectFilter::creature().other_than_target(0)),
            ],
            Effect::Optional {
                effect: Box::new(Effect::ExchangeControl {
                    a: Objects::Target(0),
                    b: Objects::Target(1),
                }),
            },
        )
        .with_text("I — You may exchange control of two target creatures."),
    )
    .with_ability(
        Ability::chapter(
            &[2],
            vec![
                TargetSpec::object(nonbasic_noncreature())
                    .together(Together::Share(SharedQuality::CardType)),
                TargetSpec::object(nonbasic_noncreature()),
            ],
            Effect::Optional {
                effect: Box::new(Effect::ExchangeControl {
                    a: Objects::Target(0),
                    b: Objects::Target(1),
                }),
            },
        )
        .with_text("II — You may exchange control of two target nonbasic, noncreature permanents that share a card type."),
    )
    .with_ability(
        Ability::chapter(
            &[3],
            vec![TargetSpec::player()],
            Effect::seq(vec![lose(3, PlayerRef::Target(0)), Effect::gain_life(3)]),
        )
        .with_text("III — Target player loses 3 life and you gain 3 life."),
    )
}
