use crate::helpers::*;
use crate::ids::JACKAL_GENIUS_GENETICIST;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Jackal, Genius Geneticist: Trample
// Whenever you cast a creature spell with mana value equal to Jackal's power, copy that spell, except the copy isn't legendary. Then put a +1/+1 counter on Jackal. (The copy becomes a token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JACKAL_GENIUS_GENETICIST,
        "Jackal, Genius Geneticist",
        "{G}{U}",
        &["Human", "Scientist", "Villain"],
        1,
        1,
    )
    .legendary()
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(
                ObjectFilter::spell()
                    .with_type(CardType::Creature)
                    .mana_value_amount(Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    }),
            ),
            vec![],
            Effect::seq(vec![
                Effect::copy_spell_same_targets(Objects::Triggering).copy_except(CopyExceptions {
                        not_legendary: true,
                        ..Default::default()
                    }),
                plus_one_counter(Objects::This),
            ]),
        )
        .with_text("Whenever you cast a creature spell with mana value equal to Jackal's power, copy that spell, except the copy isn't legendary. Then put a +1/+1 counter on Jackal. (The copy becomes a token.)"),
    )
}
