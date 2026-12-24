use crate::helpers::*;
use crate::ids::MIRROR_ENTITY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;

// Mirror Entity: Changeling (This card is every creature type.)
// {X}: Until end of turn, creatures you control have base power and toughness X/X and gain all creature types.
pub fn card() -> CardDefinition {
    let mine = || Objects::Matching(creatures_you_control());
    CardDefinition::creature(MIRROR_ENTITY, "Mirror Entity", "{2}{W}", &["Shapeshifter"], 1, 1)
        .with_keywords(&[Keyword::Changeling])
        .with_ability(
            Ability::activated(
                vec![mana("{X}")],
                vec![],
                // Rule 611.2c: the creatures you control as it resolves.
                Effect::seq(vec![
                    Effect::set_base_power_toughness(mine(), Amount::X, Amount::X, true),
                    Effect::until_end_of_turn(
                        mine(),
                        ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            all_creature_types: true,
                            ..Default::default()
                        }),
                    ),
                ]),
            )
            .with_text("{X}: Until end of turn, creatures you control have base power and toughness X/X and gain all creature types."),
        )
}
