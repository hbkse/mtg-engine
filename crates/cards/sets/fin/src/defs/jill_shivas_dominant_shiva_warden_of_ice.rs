use crate::helpers::*;
use crate::ids::JILL_SHIVAS_DOMINANT_SHIVA_WARDEN_OF_ICE;
use mtg_engine_core::ability::{Ability, Cost, Restriction, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Jill, Shiva's Dominant: When Jill enters, return up to one other target nonland permanent to its owner's hand.
// {3}{U}{U}, {T}: Exile Jill, then return it to the battlefield transformed under its owner's control. Activate only as a sorcery.
// // Shiva, Warden of Ice: (As this Saga enters and after your draw step, add a lore counter.)
// I, II — Mesmerize — Target creature can't be blocked this turn.
// III — Cold Snap — Tap all lands your opponents control. Exile Shiva, then return it to the battlefield (front face up).
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JILL_SHIVAS_DOMINANT_SHIVA_WARDEN_OF_ICE,
        "Jill, Shiva's Dominant",
        "{2}{U}",
        &["Human", "Noble", "Warrior"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(nonland_permanent()).other().optional()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When Jill enters, return up to one other target nonland permanent to its owner's hand."),
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{3}{U}{U}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::This).named("exiled"),
                Effect::put_onto_battlefield_transformed(
                    Objects::named("exiled"),
                    PlayerRef::OwnerOfThis,
                    None,
                ),
            ]),
        )
        .with_text("{3}{U}{U}, {T}: Exile Jill, then return it to the battlefield transformed under its owner's control. Activate only as a sorcery."),
    )
    .with_back_face(
        CardDefinition::saga(
            JILL_SHIVAS_DOMINANT_SHIVA_WARDEN_OF_ICE,
            "Shiva, Warden of Ice",
            "",
        )
        .also_type(CardType::Creature)
        .with_subtypes(&["Saga", "Elemental"])
        .legendary()
        .with_pt(4, 5)
        // Rule 204: its color indicator.
        .with_color_indicator(&[Color::Blue])
        .with_ability(
            Ability::chapter(
                &[1, 2],
                vec![TargetSpec::creature()],
                Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
            )
            .with_text("I, II — Mesmerize — Target creature can't be blocked this turn."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::seq(vec![
                    Effect::Tap(Objects::Matching(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .opponent_controls(),
                    )),
                    Effect::exile(Objects::This).named("exiled"),
                    // Rule 712.11: it enters front face up by itself.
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
            .with_text("III — Cold Snap — Tap all lands your opponents control. Exile Shiva, then return it to the battlefield (front face up)."),
        ),
    )
}
