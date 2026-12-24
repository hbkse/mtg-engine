use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

/// Young Hero (rule 111.10r): a colorless Aura Role enchantment token with
/// enchant creature and "Enchanted creature has 'Whenever this creature
/// attacks, if its toughness is 3 or less, put a +1/+1 counter on it.'"
/// (an intervening "if", 603.4).
pub fn token() -> CardDefinition {
    CardDefinition::role_token("Young Hero").with_ability(Ability::Static(
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::triggered_if(
                    Trigger::this_attacks(),
                    Condition::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::creature().max_toughness(3),
                    },
                    vec![],
                    Effect::PutCounters {
                        on: Objects::This,
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(1),
                    },
                )
                .with_text(
                    "Whenever this creature attacks, if its toughness is 3 or less, put a +1/+1 counter on it.",
                ),
            ),
        },
    ))
}
