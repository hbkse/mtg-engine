use crate::helpers::*;
use crate::ids::GIDEON_THE_OATHSWORN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CharacteristicChanges, Condition, DamageShield, DamageTo, Effect, Objects,
};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Gideon, the Oathsworn: Whenever you attack with two or more non-Gideon creatures, put a +1/+1 counter on each of those creatures.
// +2: Until end of turn, Gideon becomes a 5/5 white Soldier creature that's still a planeswalker. Prevent all damage that would be dealt to him this turn.
// −9: Exile Gideon and each creature your opponents control.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        GIDEON_THE_OATHSWORN,
        "Gideon, the Oathsworn",
        "{4}{W}{W}",
        "Gideon",
        4,
    )
    .legendary()
    .with_ability(
        // Rules 508.3d / 603.2c: one trigger for the declaration; "those
        // creatures" are the non-Gideon attackers (`Objects::named("them")`), and
        // the intervening "if" counts them (`Amount::EventAmount`).
        Ability::triggered_if(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::Attacked).object(
                    ObjectFilter::creature()
                        .you_control()
                        .not_subtype("Gideon"),
                ),
            ),
            Condition::AmountAtLeast {
                amount: Amount::EventAmount,
                n: 2,
            },
            vec![],
            plus_one_counter(Objects::named("them")),
        )
        .with_text("Whenever you attack with two or more non-Gideon creatures, put a +1/+1 counter on each of those creatures."),
    )
    .with_ability(
        Ability::loyalty(
            2,
            vec![],
            Effect::seq(vec![
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: strings(&["Soldier"]),
                        set_colors: Some(vec![Color::White]),
                        set_base_pt: Some((5, 5)),
                        ..Default::default()
                    }),
                ),
                DamageShield::to(DamageTo::Each(ObjectFilter::attached_self())).effect(),
            ]),
        )
        .with_text("+2: Until end of turn, Gideon becomes a 5/5 white Soldier creature that's still a planeswalker. Prevent all damage that would be dealt to him this turn."),
    )
    .with_ability(
        Ability::loyalty(
            -9,
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::Matching(opponents_creature())),
                Effect::exile(Objects::This),
            ]),
        )
        .with_text("−9: Exile Gideon and each creature your opponents control."),
    )
}
