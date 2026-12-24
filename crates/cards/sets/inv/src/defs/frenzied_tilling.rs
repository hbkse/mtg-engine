use crate::helpers::*;
use crate::ids::FRENZIED_TILLING;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Frenzied Tilling: Destroy target land. Search your library for a basic land card, put that card onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FRENZIED_TILLING, "Frenzied Tilling", "{3}{R}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            search_basic_lands(1, CardDestination::BattlefieldTapped),
        ]),
    )
}
