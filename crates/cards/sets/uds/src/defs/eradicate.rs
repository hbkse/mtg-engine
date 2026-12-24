use crate::helpers::*;
use crate::ids::ERADICATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Eradicate: Exile target nonblack creature. Search its controller's graveyard, hand, and library for all cards with the same name as that creature and exile them. Then that player shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ERADICATE, "Eradicate", "{2}{B}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().not_color(Color::Black),
        )],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            exile_all_with_that_name(),
        ]),
    )
}
