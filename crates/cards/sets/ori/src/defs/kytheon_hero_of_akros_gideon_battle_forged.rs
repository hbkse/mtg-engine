use crate::helpers::*;
use crate::ids::KYTHEON_HERO_OF_AKROS_GIDEON_BATTLE_FORGED;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{
    Amount, CharacteristicChanges, Condition, DamageShield, DamageTo, Effect, ForAsLongAs, Objects,
    PlayerRef,
};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Kytheon, Hero of Akros: At end of combat, if Kytheon and at least two other creatures attacked this combat, exile Kytheon, then return him to the battlefield transformed under his owner's control.
// {2}{W}: Kytheon gains indestructible until end of turn.
// // Gideon, Battle-Forged: +2: Up to one target creature an opponent controls attacks Gideon during its controller's next turn if able.
// +1: Until your next turn, target creature gains indestructible. Untap that creature.
// 0: Until end of turn, Gideon becomes a 4/4 Human Soldier creature with indestructible that's still a planeswalker. Prevent all damage that would be dealt to him this turn.
pub fn card() -> CardDefinition {
    let attacked = |what: ObjectFilter| EventFilter::new(EventKind::Attacked).object(what);
    CardDefinition::creature(
        KYTHEON_HERO_OF_AKROS_GIDEON_BATTLE_FORGED,
        "Kytheon, Hero of Akros",
        "{W}",
        &["Human", "Soldier"],
        2,
        1,
    )
    .legendary()
    .with_ability(
        // Rules 506.1 / 603.4: an intervening "if" over the attackers of
        // this combat (each one counted, even if it has left combat).
        Ability::triggered_if(
            Trigger::step_begins(Step::EndOfCombat, Who::Any),
            Condition::All(vec![
                Condition::Happened {
                    event: attacked(ObjectFilter::attached_self()),
                    window: Window::ThisCombat,
                },
                Condition::AmountAtLeast {
                    amount: Amount::CountEvents {
                        event: attacked(ObjectFilter::creature().other()),
                        window: Window::ThisCombat,
                    },
                    n: 2,
                },
            ]),
            vec![],
            // Rule 712.11a; "him" is the permanent, not a card he became
            // after leaving (400.7).
            Effect::seq(vec![
                Effect::exile(Objects::Matching(ObjectFilter::attached_self())).named("exiled"),
                Effect::put_onto_battlefield_transformed(
                    Objects::named("exiled"),
                    PlayerRef::OwnerOfThis,
                    None,
                ),
            ]),
        )
        .with_text("At end of combat, if Kytheon and at least two other creatures attacked this combat, exile Kytheon, then return him to the battlefield transformed under his owner's control."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}")],
            vec![],
            Effect::gain_keyword(Objects::This, Indestructible),
        )
        .with_text("{2}{W}: Kytheon gains indestructible until end of turn."),
    )
    .with_back_face(
        CardDefinition::planeswalker(
            KYTHEON_HERO_OF_AKROS_GIDEON_BATTLE_FORGED,
            "Gideon, Battle-Forged",
            "",
            "Gideon",
            3,
        )
        .legendary()
        // Rule 204: its color indicator.
        .with_color_indicator(&[Color::White])
        .with_ability(
            Ability::loyalty(
                2,
                vec![TargetSpec::object(ObjectFilter::creature().opponent_controls()).optional()],
                // Rules 508.1d / 611.2a: a requirement on that creature,
                // only during its controller's next turn; "Gideon" is this
                // planeswalker (as this object, 400.7).
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::DuringNextTurn(PlayerRef::ControllerOfTarget(0)),
                    effect: Box::new(Effect::restrict(
                        Objects::Target(0),
                        Restriction::AttacksPlaneswalkerIfAble(ObjectFilter::attached_self()),
                    )),
                },
            )
            .with_text("+2: Up to one target creature an opponent controls attacks Gideon during its controller's next turn if able."),
        )
        .with_ability(
            Ability::loyalty(
                1,
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::UntilYourNextTurn(Box::new(Effect::gain_keyword(
                        Objects::Target(0),
                        Indestructible,
                    ))),
                    Effect::Untap(Objects::Target(0)),
                ]),
            )
            .with_text("+1: Until your next turn, target creature gains indestructible. Untap that creature."),
        )
        .with_ability(
            Ability::loyalty(
                0,
                vec![],
                Effect::seq(vec![
                    // Rules 613.1d / 613.4b: still a planeswalker.
                    Effect::Continuous {
                        what: Objects::This,
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_types: vec![Creature],
                            add_subtypes: strings(&["Human", "Soldier"]),
                            set_base_pt: Some((4, 4)),
                            add_abilities: vec![Ability::Keyword(Indestructible)],
                            ..Default::default()
                        }),
                        until_end_of_turn: true,
                    },
                    // Rule 615.1a.
                    DamageShield::to(DamageTo::Each(ObjectFilter::attached_self())).effect(),
                ]),
            )
            .with_text("0: Until end of turn, Gideon becomes a 4/4 Human Soldier creature with indestructible that's still a planeswalker. Prevent all damage that would be dealt to him this turn."),
        ),
    )
}
