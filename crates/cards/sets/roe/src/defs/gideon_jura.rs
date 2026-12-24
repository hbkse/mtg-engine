use crate::ids::GIDEON_JURA;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CharacteristicChanges, DamageShield, DamageTo, Effect, ForAsLongAs, Objects, PlayerRef,
};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gideon Jura: +2: During target opponent's next turn, creatures that player controls attack Gideon Jura if able.
// −2: Destroy target tapped creature.
// 0: Until end of turn, Gideon Jura becomes a 6/6 Human Soldier creature that's still a planeswalker. Prevent all damage that would be dealt to him this turn.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(GIDEON_JURA, "Gideon Jura", "{3}{W}{W}", "Gideon", 6)
        .legendary()
        .with_ability(
            Ability::loyalty(
                2,
                vec![TargetSpec::opponent()],
                // Rules 611.2c / 508.1d: a rule for that player's next turn,
                // so creatures they get during it must attack Gideon too.
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::DuringNextTurn(PlayerRef::Target(0)),
                    effect: Box::new(Effect::player_gets(
                        PlayerRef::Target(0),
                        StaticAbility::Restriction {
                            filter: ObjectFilter::creature().you_control(),
                            restriction: Restriction::AttacksPlaneswalkerIfAble(
                                ObjectFilter::attached_self(),
                            ),
                        },
                    )),
                },
            )
            .with_text("+2: During target opponent's next turn, creatures that player controls attack Gideon Jura if able."),
        )
        .with_ability(
            Ability::loyalty(
                -2,
                vec![TargetSpec::object(ObjectFilter::creature().tapped(true))],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("−2: Destroy target tapped creature."),
        )
        .with_ability(
            Ability::loyalty(
                0,
                vec![],
                Effect::seq(vec![
                    Effect::until_end_of_turn(
                        Objects::This,
                        ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_types: vec![CardType::Creature],
                            add_subtypes: vec!["Human".into(), "Soldier".into()],
                            set_base_pt: Some((6, 6)),
                            ..Default::default()
                        }),
                    ),
                    // Rule 615.1a: for the turn.
                    // A prevention effect of the resolved ability, not an ability of
                    // the planeswalker (it survives "loses all abilities").
                    DamageShield::to(DamageTo::Each(ObjectFilter::attached_self())).effect(),
                ]),
            )
            .with_text("0: Until end of turn, Gideon Jura becomes a 6/6 Human Soldier creature that's still a planeswalker. Prevent all damage that would be dealt to him this turn."),
        )
}
