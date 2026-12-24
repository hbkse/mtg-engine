use crate::helpers::*;
use crate::ids::GIDEON_MARTIAL_PARAGON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Gideon, Martial Paragon: +2: Untap all creatures you control. Those creatures get +1/+1 until end of turn.
// 0: Until end of turn, Gideon becomes a 5/5 Human Soldier creature with indestructible that's still a planeswalker. Prevent all damage that would be dealt to him this turn.
// −10: Creatures you control get +2/+2 until end of turn. Tap all creatures your opponents control.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        GIDEON_MARTIAL_PARAGON,
        "Gideon, Martial Paragon",
        "{4}{W}",
        "Gideon",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            2,
            vec![],
            Effect::seq(vec![{
                // Rule 611.2c: the creatures as the ability resolves.
                Effect::Untap(Objects::Matching(creatures_you_control()))
            }, pump_team(1, 1)]),
        )
        .with_text("+2: Untap all creatures you control. Those creatures get +1/+1 until end of turn."),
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
                        add_subtypes: strings(&["Human", "Soldier"]),
                        set_base_pt: Some((5, 5)),
                        add_abilities: vec![Ability::Keyword(Keyword::Indestructible)],
                        ..Default::default()
                    }),
                ),
                DamageShield::to(DamageTo::Each(ObjectFilter::attached_self())).effect(),
            ]),
        )
        .with_text("0: Until end of turn, Gideon becomes a 5/5 Human Soldier creature with indestructible that's still a planeswalker. Prevent all damage that would be dealt to him this turn."),
    )
    .with_ability(
        Ability::loyalty(
            -10,
            vec![],
            Effect::seq(vec![
                pump_team(2, 2),
                Effect::Tap(Objects::Matching(opponents_creature())),
            ]),
        )
        .with_text("−10: Creatures you control get +2/+2 until end of turn. Tap all creatures your opponents control."),
    )
}
