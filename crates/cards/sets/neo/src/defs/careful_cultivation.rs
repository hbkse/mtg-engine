use crate::helpers::*;
use crate::ids::CAREFUL_CULTIVATION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Reach, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Careful Cultivation: Enchant artifact or creature
// As long as enchanted permanent is a creature, it gets +1/+3 and has reach and "{T}: Add {G}{G}."
// Channel — {1}{G}, Discard this card: Create a 1/1 green Human Monk creature token with "{T}: Add {G}."
pub fn card() -> CardDefinition {
    let is_creature = || Condition::Matches {
        what: Objects::Attached,
        filter: ObjectFilter::creature(),
    };
    CardDefinition::aura(
        CAREFUL_CULTIVATION,
        "Careful Cultivation",
        "{2}{G}",
        ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Creature]),
    )
    .with_ability(Ability::as_long_as(
        is_creature(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(3),
        },
    ))
    .with_ability(Ability::as_long_as(
        is_creature(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::Keyword(Reach)),
        },
    ))
    .with_ability(Ability::as_long_as(
        is_creature(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(mana_ability(
                vec![Cost::Tap],
                Effect::produce(ManaProduce::Fixed(vec![ManaType::Green, ManaType::Green])),
            )),
        },
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}"), Cost::DiscardThis],
            vec![],
            Effect::create_tokens(token("neo", token_ids::HUMAN_MONK), 1),
        )
        .with_text("Channel — {1}{G}, Discard this card: Create a 1/1 green Human Monk creature token with \"{T}: Add {G}.\""),
    )
}
