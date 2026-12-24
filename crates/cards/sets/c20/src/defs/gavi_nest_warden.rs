use crate::helpers::*;
use crate::ids::GAVI_NEST_WARDEN;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Gavi, Nest Warden: You may pay {0} rather than pay the cycling cost of the first card you cycle each turn.
// Whenever you draw your second card each turn, create a 2/2 red and white Dinosaur Cat creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GAVI_NEST_WARDEN,
        "Gavi, Nest Warden",
        "{2}{U}{R}{W}",
        &["Human", "Shaman"],
        2,
        5,
    )
    .legendary()
    // Rules 118.9 / 702.29a.
    .with_ability(Ability::Static(
        StaticAbility::alternative_activation_cost(KeywordAbility::Cycling, "{0}")
            .first_each_turn(),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![],
            Effect::create_tokens(token("c20", token_ids::DINOSAUR_CAT), 1),
        )
        .with_text("Whenever you draw your second card each turn, create a 2/2 red and white Dinosaur Cat creature token."),
    )
}
