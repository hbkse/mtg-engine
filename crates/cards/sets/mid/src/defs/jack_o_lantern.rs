use crate::helpers::*;
use crate::ids::JACK_O_LANTERN;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Jack-o'-Lantern: {1}, {T}, Sacrifice this artifact: Exile up to one target card from a graveyard. Draw a card.
// {1}, Exile this card from your graveyard: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(JACK_O_LANTERN, "Jack-o'-Lantern", "{1}")
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard()).optional()],
                Effect::seq(vec![Effect::exile(Objects::Target(0)), Effect::draw(1)]),
            )
            .with_text("{1}, {T}, Sacrifice this artifact: Exile up to one target card from a graveyard. Draw a card."),
        )
        // Rule 605.1a: it has no target and could add mana, so it's a mana
        // ability; it works from the graveyard (113.6).
        .with_ability(Ability::Activated(ActivatedAbility {
            from_graveyard: true,
            mana_ability: true,
            ..ActivatedAbility::new(
                vec![mana("{1}"), Cost::ExileThis],
                vec![],
                Effect::produce(ManaProduce::Choice {
                    options: ANY_COLOR.to_vec(),
                    count: 1,
                }),
            )
        }))
}
