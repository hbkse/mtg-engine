use crate::helpers::*;
use crate::ids::AGATHAS_SOUL_CAULDRON;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Agatha's Soul Cauldron: You may spend mana as though it were mana of any color to activate abilities of creatures you control.
// Creatures you control with +1/+1 counters on them have all activated abilities of all creature cards exiled with Agatha's Soul Cauldron.
// {T}: Exile target card from a graveyard. When a creature card is exiled this way, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(AGATHAS_SOUL_CAULDRON, "Agatha's Soul Cauldron", "{2}")
        .legendary()
        // Rule 609.4b: any mana, colorless included.
        .with_ability(Ability::Static(StaticAbility::SpendAsThoughAnyColor {
 any_type: false,
            mana: None,
            abilities_of: creatures_you_control(),
        }))
        // Rules 613.1f, 607.2a: the cards its last ability exiled.
        .with_ability(Ability::Static(
            StaticAbility::has_abilities_of(
                ObjectFilter::card_in_exile()
                    .exiled_with_source()
                    .with_type(CardType::Creature),
                false,
            )
            .given_to(creatures_you_control().with_counter(CounterKind::PlusOnePlusOne)),
        ))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                Effect::seq(vec![
                    Effect::ExileWithSource(Objects::Target(0)).named("exiled"),
                    // Rule 603.12: a reflexive trigger.
                    Effect::when(
                        Condition::Matches {
                            what: Objects::named("exiled"),
                            filter: ObjectFilter::card_in_exile().with_type(CardType::Creature),
                        },
                        Effect::ReflexiveTrigger {
                            targets: vec![TargetSpec::object(creatures_you_control())],
                            effect: Box::new(plus_counter(0)),
                        },
                    ),
                ]),
            )
            .with_text("{T}: Exile target card from a graveyard. When a creature card is exiled this way, put a +1/+1 counter on target creature you control."),
        )
}
