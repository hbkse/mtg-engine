use crate::helpers::*;
use crate::ids::KINDRED_CHARGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Kindred Charge: Choose a creature type. For each creature you control of the chosen type, create a token that's a copy of that creature. Those tokens gain haste. Exile them at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(KINDRED_CHARGE, "Kindred Charge", "{4}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCreatureType,
            token_copy(
                Objects::Matching(creatures_you_control().chosen_type()),
                CopyExceptions::default(),
            )
            .named("created"),
            gains_keyword_indefinitely(Objects::named("created"), Keyword::Haste),
            // Rule 603.7c: the tokens created here.
            at_next_end_step(Effect::exile(Objects::named("created"))),
        ]),
    )
}
