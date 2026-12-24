use crate::helpers::*;
use crate::ids::REVERBERATING_SUMMONS;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Reverberating Summons: At the beginning of each combat, if you've cast two or more spells this turn, this enchantment becomes a 3/3 Monk creature with haste in addition to its other types until end of turn.
// {1}{R}, Discard your hand, Sacrifice this enchantment: Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(REVERBERATING_SUMMONS, "Reverberating Summons", "{1}{R}")
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::BeginningOfCombat, Who::Any),
                Condition::AmountAtLeast {
                    amount: Amount::spells_cast_this_turn(ObjectFilter::spell()),
                    n: 2,
                },
                vec![],
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Monk".to_string()],
                        set_base_pt: Some((3, 3)),
                        add_abilities: vec![Ability::Keyword(Keyword::Haste)],
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            )
            .with_text("At the beginning of each combat, if you've cast two or more spells this turn, this enchantment becomes a 3/3 Monk creature with haste in addition to its other types until end of turn."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}{R}"), Cost::DiscardHand, Cost::SacrificeThis],
                vec![],
                Effect::draw(2),
            )
            .with_text("{1}{R}, Discard your hand, Sacrifice this enchantment: Draw two cards."),
        )
}
