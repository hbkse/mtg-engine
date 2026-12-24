use crate::helpers::*;
use crate::ids::OAKHOLLOW_VILLAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::{ManaRestriction, ManaType::*};
use mtg_engine_core::target::ObjectFilter;

// Oakhollow Village: {T}: Add {C}.
// {T}: Add {G}. Spend this mana only to cast a creature spell.
// {G}, {T}: Put a +1/+1 counter on each Frog, Rabbit, Raccoon, or Squirrel you control that entered the battlefield this turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(OAKHOLLOW_VILLAGE, "Oakhollow Village")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![Green]),
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().with_type(CardType::Creature)),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{G}"), Cost::Tap],
                vec![],
                plus_one_counter(Objects::Matching(
                    ObjectFilter::permanent()
                        .you_control()
                        .subtype("Frog")
                        .subtype("Rabbit")
                        .subtype("Raccoon")
                        .subtype("Squirrel")
                        .entered_zone_this_turn(),
                )),
            )
            .with_text("{G}, {T}: Put a +1/+1 counter on each Frog, Rabbit, Raccoon, or Squirrel you control that entered the battlefield this turn."),
        )
}
