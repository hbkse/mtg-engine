use crate::helpers::*;
use crate::ids::CASTLE_DOOM;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType::*};
use mtg_engine_core::target::ObjectFilter;

// Castle Doom: {T}: Add {C}.
// {T}: Add one mana of any color. Spend this mana only to cast an artifact spell.
// {3}, {T}, Sacrifice an artifact: Create a 3/3 colorless Robot Villain artifact creature token named Doombot. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::land(CASTLE_DOOM, "Castle Doom")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            },
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().with_type(Artifact)),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
        .with_ability(
            Ability::activated_sorcery(
                vec![
                    mana("{3}"),
                    Cost::Tap,
                    Cost::SacrificeMatching(ObjectFilter::permanent().with_type(Artifact)),
                ],
                vec![],
                Effect::create_tokens(token("msh", token_ids::DOOMBOT), 1),
            )
            .with_text("{3}, {T}, Sacrifice an artifact: Create a 3/3 colorless Robot Villain artifact creature token named Doombot. Activate only as a sorcery."),
        )
}
