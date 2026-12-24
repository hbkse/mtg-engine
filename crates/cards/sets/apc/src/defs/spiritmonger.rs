use crate::helpers::*;
use crate::ids::SPIRITMONGER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Spiritmonger: Whenever this creature deals damage to a creature, put a +1/+1 counter on this creature.
// {B}: Regenerate this creature.
// {G}: This creature becomes the color of your choice until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPIRITMONGER, "Spiritmonger", "{3}{B}{G}", &["Beast"], 6, 6)
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached_self(),
                    None,
                    DamageRecipient::Creature,
                ),
                vec![],
                put_counters(Objects::This, CounterKind::PlusOnePlusOne, 1),
            )
            .with_text("Whenever this creature deals damage to a creature, put a +1/+1 counter on this creature."),
        )
        .with_ability(
            Ability::activated(vec![mana("{B}")], vec![], Effect::regenerate(Objects::This))
                .with_text("{B}: Regenerate this creature."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{G}")],
                vec![],
                Effect::seq(vec![
                    Effect::ChooseColor,
                    // Rules 608.2d / 611.2c: the color chosen is fixed into
                    // the effect as it's created.
                    Effect::Continuous {
                        what: Objects::This,
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            set_chosen_color: true,
                            ..Default::default()
                        }),
                        until_end_of_turn: true,
                    },
                ]),
            )
            .with_text("{G}: This creature becomes the color of your choice until end of turn."),
        )
}
