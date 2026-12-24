use crate::helpers::*;
use crate::ids::HATE_MIRAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Hate Mirage: Choose up to two target creatures you don't control. For each of those creatures, create a token that's a copy of that creature. Those tokens gain haste. Exile them at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HATE_MIRAGE, "Hate Mirage", "{3}{R}").spell(
        vec![
            TargetSpec::object(
                ObjectFilter::creature().except(ObjectFilter::permanent().you_control()),
            )
            .up_to(Amount::Fixed(2)),
        ],
        Effect::seq(vec![
            token_copy(Objects::EachTarget, CopyExceptions::default()).named("created"),
            // Rule 611.2a: no duration, and not part of the copy.
            gains_keyword_indefinitely(Objects::named("created"), Keyword::Haste),
            // Rule 603.7c: the tokens created here.
            at_next_end_step(Effect::exile(Objects::named("created"))),
        ]),
    )
}
