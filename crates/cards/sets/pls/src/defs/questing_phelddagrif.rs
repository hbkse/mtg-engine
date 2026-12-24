use crate::helpers::*;
use crate::ids::QUESTING_PHELDDAGRIF;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Questing Phelddagrif: {G}: This creature gets +1/+1 until end of turn. Target opponent creates a 1/1 green Hippo creature token.
// {W}: This creature gains protection from black and from red until end of turn. Target opponent gains 2 life.
// {U}: This creature gains flying until end of turn. Target opponent may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUESTING_PHELDDAGRIF,
        "Questing Phelddagrif",
        "{1}{G}{W}{U}",
        &["Phelddagrif"],
        4,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G}")],
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::This,
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(1),
                },
                // Scryfall has no token for this one (no Planeshift tokens).
                Effect::create_tokens_for(
                    PlayerRef::Target(0),
                    CardDefinition::creature_token("Hippo", &[Color::Green], &["Hippo"], 1, 1),
                    Amount::Fixed(1),
                ),
            ]),
        )
        .with_text("{G}: This creature gets +1/+1 until end of turn. Target opponent creates a 1/1 green Hippo creature token."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}")],
            vec![TargetSpec::opponent()],
            // Rule 702.16g: two protection abilities.
            Effect::seq(vec![
                Effect::gain_ability(
                        Objects::This,
                        Ability::ProtectionFrom(
                            ObjectFilter::in_zone(FilterZone::Any).color(Color::Black),
                        ),
                    ),
                Effect::gain_ability(
                        Objects::This,
                        Ability::ProtectionFrom(
                            ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
                        ),
                    ),
                Effect::GainLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Fixed(2),
                },
            ]),
        )
        .with_text("{W}: This creature gains protection from black and from red until end of turn. Target opponent gains 2 life."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}")],
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::This, Keyword::Flying),
                // Rule 608.2d: the targeted opponent chooses.
                Effect::ChosenBy {
                    chooser: PlayerRef::Target(0),
                    effect: Box::new(Effect::Optional {
                        effect: Box::new(Effect::DrawCards {
                            player: PlayerRef::Target(0),
                            count: Amount::Fixed(1),
                        }),
                    }),
                },
            ]),
        )
        .with_text("{U}: This creature gains flying until end of turn. Target opponent may draw a card."),
    )
}
