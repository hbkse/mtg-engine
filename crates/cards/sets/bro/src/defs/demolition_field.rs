use crate::helpers::*;
use crate::ids::DEMOLITION_FIELD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::*, Supertype};
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Demolition Field: {T}: Add {C}. {2}, {T}, Sacrifice this land: Destroy target nonbasic land an opponent controls. That land's controller may search their library for a basic land card, put it onto the battlefield, then shuffle. You may search your library for a basic land card, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    let may_search = || Effect::Optional {
        effect: Box::new(Effect::search_library(
            ObjectFilter::basic_land_card_in_library(),
            1,
            CardDestination::Battlefield,
        )),
    };
    CardDefinition::land(DEMOLITION_FIELD, "Demolition Field")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(Ability::activated(
            vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(Land)
                    .not_supertype(Supertype::Basic)
                    .opponent_controls(),
            )],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                // Rule 701.23a: that land's controller searches their own
                // library, if they choose to; then you may search yours.
                Effect::ForEachPlayer {
                    players: PlayerRef::ControllerOfTarget(0),
                    effect: Box::new(may_search()),
                },
                may_search(),
            ]),
        ).with_text("{2}, {T}, Sacrifice this land: Destroy target nonbasic land an opponent controls. That land's controller may search their library for a basic land card, put it onto the battlefield, then shuffle. You may search your library for a basic land card, put it onto the battlefield, then shuffle."))
}
