use crate::ids::CHANDRA_FIRE_OF_KALADESH_CHANDRA_ROARING_FLAME;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chandra, Fire of Kaladesh: Whenever you cast a red spell, untap Chandra.
// {T}: Chandra deals 1 damage to target player or planeswalker. If Chandra has dealt 3 or more damage this turn, exile her, then return her to the battlefield transformed under her owner's control.
// // Chandra, Roaring Flame: +1: Chandra deals 2 damage to target player or planeswalker.
// −2: Chandra deals 2 damage to target creature.
// −7: Chandra deals 6 damage to each opponent. Each player dealt damage this way gets an emblem with "At the beginning of your upkeep, this emblem deals 3 damage to you."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHANDRA_FIRE_OF_KALADESH_CHANDRA_ROARING_FLAME,
        "Chandra, Fire of Kaladesh",
        "{1}{R}{R}",
        &["Human", "Shaman"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().color(Color::Red)),
            vec![],
            Effect::Untap(Objects::This),
        )
        .with_text("Whenever you cast a red spell, untap Chandra."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::player_or_planeswalker()],
            Effect::seq(vec![
                Effect::damage(1, 0),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::SumEvents {
                            event: EventFilter::new(EventKind::DamageDealt)
                                .source(ObjectFilter::attached_self()),
                            window: Window::ThisTurn,
                        },
                        n: 3,
                    },
                    // Rule 712.11a; "her" is the permanent, not a card she
                    // became after leaving (400.7).
                    Effect::seq(vec![
                        Effect::exile(Objects::Matching(ObjectFilter::attached_self())).named("exiled"),
                        Effect::put_onto_battlefield_transformed(Objects::named("exiled"), PlayerRef::OwnerOfThis, None),
                    ]),
                ),
            ]),
        )
        .with_text("{T}: Chandra deals 1 damage to target player or planeswalker. If Chandra has dealt 3 or more damage this turn, exile her, then return her to the battlefield transformed under her owner's control."),
    )
    .with_back_face(
        CardDefinition::planeswalker(
            CHANDRA_FIRE_OF_KALADESH_CHANDRA_ROARING_FLAME,
            "Chandra, Roaring Flame",
            "",
            "Chandra",
            4,
        )
        .legendary()
        // Rule 204: its color indicator.
        .with_color_indicator(&[Color::Red])
        .with_ability(
            Ability::loyalty(1, vec![TargetSpec::player_or_planeswalker()], Effect::damage(2, 0))
                .with_text("+1: Chandra deals 2 damage to target player or planeswalker."),
        )
        .with_ability(
            Ability::loyalty(-2, vec![TargetSpec::creature()], Effect::damage(2, 0))
                .with_text("−2: Chandra deals 2 damage to target creature."),
        )
        .with_ability(
            // Two players: each opponent in turn, and an emblem (rule 114.2)
            // for the one actually dealt damage (120.3).
            Ability::loyalty(
                -7,
                vec![],
                Effect::ForEachPlayer {
                    players: PlayerRef::EachOpponent,
                    effect: Box::new(Effect::seq(vec![
                        Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Players(PlayerRef::ThatPlayer),
                            amount: Amount::Fixed(6),
                        }.named("damaged"),
                        Effect::when(
                            Condition::AmountAtLeast {
                                amount: Amount::named("damaged"),
                                n: 1,
                            },
                            Effect::CreateEmblem {
                                abilities: vec![Ability::triggered(
                                    Trigger::your_upkeep(),
                                    vec![],
                                    Effect::DealDamage {
                                        from: Objects::This,
                                        to: DamageTo::Players(PlayerRef::Controller),
                                        amount: Amount::Fixed(3),
                                    },
                                )
                                .with_text("At the beginning of your upkeep, this emblem deals 3 damage to you.")],
                                player: PlayerRef::ThatPlayer,
                            },
                        ),
                    ])),
                },
            )
            .with_text("−7: Chandra deals 6 damage to each opponent. Each player dealt damage this way gets an emblem with \"At the beginning of your upkeep, this emblem deals 3 damage to you.\""),
        ),
    )
}
