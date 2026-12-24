use crate::helpers::*;
use crate::ids::HOOFPRINTS_OF_THE_STAG;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Hoofprints of the Stag: Whenever you draw a card, you may put a hoofprint counter on this enchantment.
// {2}{W}, Remove four hoofprint counters from this enchantment: Create a 4/4 white Elemental creature token with flying. Activate only during your turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HOOFPRINTS_OF_THE_STAG, "Hoofprints of the Stag", "{1}{W}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Elemental"])
        .with_ability(
            Ability::triggered(
                Trigger::draws(Who::You, None),
                vec![],
                Effect::Optional {
                    effect: Box::new(put_counters(
                        Objects::This,
                        named("hoofprint"),
                        1,
                    )),
                },
            )
            .with_text("Whenever you draw a card, you may put a hoofprint counter on this enchantment."),
        )
        .with_ability(
            activated(
                vec![
                    mana("{2}{W}"),
                    Cost::RemoveCounters {
                        counter: named("hoofprint"),
                        count: 4,
                    },
                ],
                vec![],
                Effect::create_tokens(token("lrw", token_ids::ELEMENTAL_4_4_WHITE), 1),
                false,
                false,
                Some(Condition::YourTurn),
            )
            .with_text("{2}{W}, Remove four hoofprint counters from this enchantment: Create a 4/4 white Elemental creature token with flying. Activate only during your turn."),
        )
}
