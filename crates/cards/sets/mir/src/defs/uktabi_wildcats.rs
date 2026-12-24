use crate::helpers::*;
use crate::ids::UKTABI_WILDCATS;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Uktabi Wildcats: Uktabi Wildcats's power and toughness are each equal to the number of Forests you control.
// {G}, Sacrifice a Forest: Regenerate this creature.
pub fn card() -> CardDefinition {
    let forests = || count(ObjectFilter::permanent().subtype("Forest").you_control());
    CardDefinition::creature(UKTABI_WILDCATS, "Uktabi Wildcats", "{4}{G}", &["Cat"], 0, 0)
        .star_pt(true, true)
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: forests(),
                toughness: forests(),
            },
        ))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{G}"),
                    Cost::SacrificeMatching(
                        ObjectFilter::permanent().subtype("Forest").you_control(),
                    ),
                ],
                vec![],
                Effect::regenerate(Objects::This),
            )
            .with_text("{G}, Sacrifice a Forest: Regenerate this creature."),
        )
}
