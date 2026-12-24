use crate::helpers::count;
use crate::ids::FEAR_OF_THE_DARK;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Fear of the Dark: Whenever this creature attacks, if defending player controls no Glimmer creatures, it gains menace and deathtouch until end of turn. (A creature with menace can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEAR_OF_THE_DARK,
        "Fear of the Dark",
        "{4}{B}",
        &["Nightmare"],
        5,
        5,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: count(
                    ObjectFilter::creature()
                        .subtype("Glimmer")
                        .controlled_by(ControllerFilter::DefendingPlayer),
                ),
                n: 1,
            })),
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::This, Menace),
                Effect::gain_keyword(Objects::This, Deathtouch),
            ]),
        )
        .with_text("Whenever this creature attacks, if defending player controls no Glimmer creatures, it gains menace and deathtouch until end of turn."),
    )
}
