use crate::helpers::*;
use crate::ids::DRAGONBROODS_RELIC;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Dragonbroods' Relic: {T}, Tap an untapped creature you control: Add one mana of any color.
// {3}{W}{U}{B}{R}{G}, Sacrifice this artifact: Create a 4/4 Dragon creature token named Reliquary Dragon that's all colors. It has flying, lifelink, and "When this token enters, it deals 3 damage to any target." Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DRAGONBROODS_RELIC, "Dragonbroods' Relic", "{1}{G}")
        .with_ability(mana_ability(
            vec![
                Cost::Tap,
                Cost::tap_matching(creatures_you_control().tapped(false), 1),
            ],
            Effect::produce(ManaProduce::Choice {
                options: ANY_COLOR.to_vec(),
                count: 1,
            }),
        ))
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{3}{W}{U}{B}{R}{G}"), Cost::SacrificeThis],
                vec![],
                Effect::create_tokens(token("tdm", token_ids::RELIQUARY_DRAGON), 1),
            )
            .with_text("{3}{W}{U}{B}{R}{G}, Sacrifice this artifact: Create a 4/4 Dragon creature token named Reliquary Dragon that's all colors. It has flying, lifelink, and \"When this token enters, it deals 3 damage to any target.\" Activate only as a sorcery."),
        )
}
