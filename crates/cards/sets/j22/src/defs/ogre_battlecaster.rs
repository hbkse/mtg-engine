use crate::helpers::*;
use crate::ids::OGRE_BATTLECASTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Ogre Battlecaster: First strike
// Whenever this creature attacks, you may cast target instant or sorcery card from your graveyard by paying {R}{R} in addition to its other costs. If that spell would be put into a graveyard, exile it instead. When you cast that spell, this creature gets +X/+0 until end of turn, where X is that spell's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OGRE_BATTLECASTER,
        "Ogre Battlecaster",
        "{2}{R}",
        &["Ogre", "Shaman"],
        3,
        3,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
            Effect::seq(vec![
                Effect::call("card", Objects::Target(0)),
                Effect::may_cast(Objects::Target(0), false)
                    .cast_paying_also("{R}{R}")
                    .exiled_instead_of_graveyard()
                    .named("cast"),
                // Rules 603.12 / 400.7h: the spell the card became.
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("cast"),
                        n: 1,
                    },
                    Effect::seq(vec![
                        Effect::call(
                            "spell",
                            Objects::Matching(
                                ObjectFilter::spell().became(Objects::named("card")),
                            ),
                        ),
                        Effect::ReflexiveTrigger {
                            targets: vec![],
                            effect: Box::new(Effect::Pump {
                                what: Objects::This,
                                power: Amount::Quantity {
                                    of: Objects::named("spell"),
                                    what: Quantity::ManaValue,
                                },
                                toughness: Amount::Fixed(0),
                            }),
                        },
                    ]),
                ),
            ]),
        )
        .with_text("Whenever this creature attacks, you may cast target instant or sorcery card from your graveyard by paying {R}{R} in addition to its other costs. If that spell would be put into a graveyard, exile it instead. When you cast that spell, this creature gets +X/+0 until end of turn, where X is that spell's mana value."),
    )
}
