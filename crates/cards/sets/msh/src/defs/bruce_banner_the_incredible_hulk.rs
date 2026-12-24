use crate::helpers::*;
use crate::ids::BRUCE_BANNER_THE_INCREDIBLE_HULK;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Bruce Banner: {X}{X}, {T}: Draw X cards. Activate only as a sorcery.
// {2}{R}{R}{G}{G}: Transform Bruce Banner. Activate only as a sorcery.
// // The Incredible Hulk: Reach, trample
// Enrage — Whenever The Incredible Hulk is dealt damage, put a +1/+1 counter on him. If he's attacking, untap him and there is an additional combat phase after this phase.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRUCE_BANNER_THE_INCREDIBLE_HULK,
        "Bruce Banner",
        "{U}",
        &["Human", "Scientist", "Hero"],
        1,
        1,
    )
    .legendary()
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{X}{X}"), Cost::Tap],
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::X,
            },
        )
        .with_text("{X}{X}, {T}: Draw X cards. Activate only as a sorcery."),
    )
    .with_ability(transform_ability("{2}{R}{R}{G}{G}", "{2}{R}{R}{G}{G}: Transform Bruce Banner. Activate only as a sorcery."))
    .with_modal_back_face(
        CardDefinition::creature(
            BRUCE_BANNER_THE_INCREDIBLE_HULK,
            "The Incredible Hulk",
            "{2}{R}{R}{G}{G}",
            &["Gamma", "Berserker", "Hero"],
            8,
            8,
        )
        .legendary()
        .with_keywords(&[Reach, Trample])
        .with_ability(
            // Enrage is an ability word (rule 207.2c).
            Ability::triggered(
                Trigger::dealt_damage(ObjectFilter::attached_self()),
                vec![],
                Effect::seq(vec![
                    Effect::plus_one_counters_on_self(1),
                    Effect::If {
                        condition: Condition::Matches {
                            what: Objects::This,
                            filter: ObjectFilter::creature().attacking(),
                        },
                        then: Box::new(Effect::seq(vec![
                            Effect::Untap(Objects::This),
                            Effect::additional_combat_phase(),
                        ])),
                        otherwise: None,
                    },
                ]),
            )
            .with_text("Enrage — Whenever The Incredible Hulk is dealt damage, put a +1/+1 counter on him. If he's attacking, untap him and there is an additional combat phase after this phase."),
        ),
    )
}
