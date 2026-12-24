use crate::helpers::*;
use crate::ids::CEMETERY_PROWLER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Cemetery Prowler: Vigilance
// Whenever this creature enters or attacks, exile a card from a graveyard.
// Spells you cast cost {1} less to cast for each card type they share with cards exiled with this creature.
pub fn card() -> CardDefinition {
    let mut card = CardDefinition::creature(
        CEMETERY_PROWLER,
        "Cemetery Prowler",
        "{1}{G}{G}",
        &["Wolf"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_graveyard(),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }
                .named("chosen"),
                Effect::ExileWithSource(Objects::named("chosen")),
            ]),
        )
        .with_text("Whenever this creature enters or attacks, exile a card from a graveyard."),
    );
    // Rules 205.2a / 601.2f / 118.7a: {1} less for each card type (205.2a)
    // the spell has that a card exiled with this creature (607.2a) also
    // has: one reduction per card type, each while such a card is exiled.
    for t in [
        CardType::Artifact,
        CardType::Battle,
        CardType::Creature,
        CardType::Enchantment,
        CardType::Instant,
        CardType::Kindred,
        CardType::Land,
        CardType::Planeswalker,
        CardType::Sorcery,
    ] {
        card = card.with_ability(Ability::as_long_as(
            Condition::AmountAtLeast {
                amount: count(
                    ObjectFilter::card_in_exile()
                        .exiled_with_source()
                        .with_type(t),
                ),
                n: 1,
            },
            StaticAbility::CostReduction {
                spells: ObjectFilter::spell().with_type(t),
                amount: 1,
                per: None,
            },
        ));
    }
    card
}
