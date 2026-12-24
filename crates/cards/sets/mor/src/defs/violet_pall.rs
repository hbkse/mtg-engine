use crate::helpers::*;
use crate::ids::VIOLET_PALL;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Violet Pall: Destroy target nonblack creature. Create a 1/1 black Faerie Rogue creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VIOLET_PALL, "Violet Pall", "{4}{B}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Faerie"])
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().with(!Predicate::Color(vec![Color::Black])),
            )],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                // You get the token, not the creature's controller.
                Effect::create_tokens(token("mor", token_ids::FAERIE_ROGUE_1_1_BLACK), 1),
            ]),
        )
}
