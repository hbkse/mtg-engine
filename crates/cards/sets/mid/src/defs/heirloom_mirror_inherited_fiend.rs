use crate::helpers::*;
use crate::ids::HEIRLOOM_MIRROR_INHERITED_FIEND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Heirloom Mirror: {1}, {T}, Pay 1 life, Discard a card: Draw a card, mill a card, then put a ritual counter on this artifact. Then if it has three or more ritual counters on it, remove them and transform it. Activate only as a sorcery.
// // Inherited Fiend: Flying
// {2}{B}: Exile target creature card from a graveyard. Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    let ritual = || CounterKind::Named("ritual".into());
    CardDefinition::artifact(HEIRLOOM_MIRROR_INHERITED_FIEND, "Heirloom Mirror", "{1}{B}")
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{1}"), Cost::Tap, Cost::PayLife(1), Cost::DiscardCard],
                vec![],
                Effect::seq(vec![
                    Effect::draw(1),
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(1),
                    },
                    Effect::PutCounters {
                        on: Objects::This,
                        counter: ritual(),
                        count: Amount::Fixed(1),
                    },
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::Quantity {
                                of: Objects::This,
                                what: Quantity::Counters(ritual()),
                            },
                            n: 3,
                        },
                        Effect::seq(vec![
                            Effect::RemoveCounters {
                                from: Objects::This,
                                counter: ritual(),
                                count: Amount::Quantity {
                                    of: Objects::This,
                                    what: Quantity::Counters(ritual()),
                                },
                            },
                            Effect::Transform(Objects::This),
                        ]),
                    ),
                ]),
            )
            .with_text("{1}, {T}, Pay 1 life, Discard a card: Draw a card, mill a card, then put a ritual counter on this artifact. Then if it has three or more ritual counters on it, remove them and transform it. Activate only as a sorcery."),
        )
        .with_back_face(
            CardDefinition::creature(
                HEIRLOOM_MIRROR_INHERITED_FIEND,
                "Inherited Fiend",
                "",
                &["Demon"],
                4,
                4,
            )
            .with_color_indicator(&[Color::Black])
            .with_keywords(&[Keyword::Flying])
            .with_ability(
                Ability::activated(
                    vec![mana("{2}{B}")],
                    vec![TargetSpec::object(
                        ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                    )],
                    Effect::seq(vec![
                        Effect::exile(Objects::Target(0)),
                        Effect::plus_one_counters_on_self(1),
                    ]),
                )
                .with_text("{2}{B}: Exile target creature card from a graveyard. Put a +1/+1 counter on this creature."),
            ),
        )
}
