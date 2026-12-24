use crate::helpers::*;
use crate::ids::GUILDMAGES_FORUM;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::mana::{Color, ManaRider, ManaType};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Guildmages' Forum: {T}: Add {C}.
// {1}, {T}: Add one mana of any color. If that mana is spent on a multicolored creature spell, that creature enters with an additional +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::land(GUILDMAGES_FORUM, "Guildmages' Forum")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(mana_ability(
            vec![mana("{1}"), Cost::Tap],
            // Rules 106.6 / 400.7a / 614.1c: the spell gains "this enters
            // with an additional +1/+1 counter", which its permanent has.
            Effect::ProduceMana {
                mana: ManaProduce::Choice {
                    options: Color::ALL
                        .iter()
                        .map(|c| ManaType::from_color(*c))
                        .collect(),
                    count: 1,
                },
                restriction: None,
                rider: Some(ManaRider::SpellGainsAbility {
                    spells: ObjectFilter::spell()
                        .with_type(CardType::Creature)
                        .multicolored(),
                    ability: Box::new(Ability::Static(StaticAbility::EntersWithCounters {
                        filter: ObjectFilter::attached_self(),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(1),
                        condition: None,
                    })),
                }),
                persistent: false,
            },
        ))
}
