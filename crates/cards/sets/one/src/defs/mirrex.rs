use crate::helpers::*;
use crate::ids::MIRREX;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::target::ObjectFilter;

// Mirrex: {T}: Add {C}.
// {T}: Add one mana of any color. Activate only if this land entered this turn.
// {3}, {T}: Create a 1/1 colorless Phyrexian Mite artifact creature token with toxic 1 and "This token can't block." (Players dealt combat damage by it also get a poison counter.)
pub fn card() -> CardDefinition {
    CardDefinition::land(MIRREX, "Mirrex")
        .with_subtypes(&["Sphere"])
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(Ability::Activated(ActivatedAbility {
            mana_ability: true,
            condition: Some(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().entered_zone_this_turn(),
            }),
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![],
                Effect::produce(ManaProduce::Choice {
                    options: ANY_COLOR.to_vec(),
                    count: 1,
                }),
            )
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![],
                Effect::create_tokens(token("one", token_ids::PHYREXIAN_MITE), 1),
            )
            .with_text("{3}, {T}: Create a 1/1 colorless Phyrexian Mite artifact creature token with toxic 1 and \"This token can't block.\""),
        )
}
