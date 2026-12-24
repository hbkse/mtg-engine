use crate::helpers::*;
use crate::ids::JOSHUA_PHOENIXS_DOMINANT_PHOENIX_WARDEN_OF_FIRE;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{TargetSpec, Together};

// Joshua, Phoenix's Dominant: When Joshua enters, discard up to two cards, then draw that many cards.
// {3}{R}{W}, {T}: Exile Joshua, then return it to the battlefield transformed under its owner's control. Activate only as a sorcery.
// // Phoenix, Warden of Fire: (As this Saga enters and after your draw step, add a lore counter.)
// I, II — Rising Flames — Phoenix deals 2 damage to each opponent.
// III — Flames of Rebirth — Return any number of target creature cards with total mana value 6 or less from your graveyard to the battlefield. Exile Phoenix, then return it to the battlefield (front face up).
// Flying, lifelink
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JOSHUA_PHOENIXS_DOMINANT_PHOENIX_WARDEN_OF_FIRE,
        "Joshua, Phoenix's Dominant",
        "{1}{R}{W}",
        &["Human", "Noble", "Wizard"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::DiscardAnyNumber {
                player: PlayerRef::Controller,
                max: Some(Amount::Fixed(2)),
            }.named("discarded"),
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::named("discarded"),
            },
        ]))
        .with_text("When Joshua enters, discard up to two cards, then draw that many cards."),
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{3}{R}{W}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::This).named("exiled"),
                Effect::put_onto_battlefield_transformed(Objects::named("exiled"), PlayerRef::OwnerOfThis, None),
            ]),
        )
        .with_text("{3}{R}{W}, {T}: Exile Joshua, then return it to the battlefield transformed under its owner's control. Activate only as a sorcery."),
    )
    .with_back_face(
        CardDefinition::saga(
            JOSHUA_PHOENIXS_DOMINANT_PHOENIX_WARDEN_OF_FIRE,
            "Phoenix, Warden of Fire",
            "",
        )
        .also_type(CardType::Creature)
        .with_subtypes(&["Saga", "Phoenix"])
        .with_pt(4, 4)
        .legendary()
        .with_color_indicator(&[Color::Red, Color::White])
        .with_keywords(&[Flying, Lifelink])
        .with_ability(
            Ability::chapter(&[1, 2], vec![], damage_each_opponent(2))
                .with_text("I, II — Rising Flames — Phoenix deals 2 damage to each opponent."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![TargetSpec::object(creature_card_in_your_graveyard())
                    .any_number()
                    .together(Together::TotalManaValueAtMost(Amount::Fixed(6)))],
                Effect::seq(vec![
                    Effect::PutOntoBattlefield {
                        what: Objects::EachTarget,
                        owner_controls: false,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    },
                    // Rule 712.11: it enters front face up by itself.
                    Effect::exile(Objects::This).named("exiled"),
                    Effect::PutOntoBattlefield {
                        what: Objects::named("exiled"),
                        owner_controls: true,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    },
                ]),
            )
            .with_text("III — Flames of Rebirth — Return any number of target creature cards with total mana value 6 or less from your graveyard to the battlefield. Exile Phoenix, then return it to the battlefield (front face up)."),
        ),
    )
}
