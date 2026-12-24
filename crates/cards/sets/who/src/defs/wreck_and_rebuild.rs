use crate::helpers::*;
use crate::ids::WRECK_AND_REBUILD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wreck and Rebuild: Choose one —
// • Destroy target artifact or enchantment.
// • Mill five cards, then you may put a land card from your graveyard onto the battlefield tapped.
// Flashback {3}{R}{G}
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WRECK_AND_REBUILD, "Wreck and Rebuild", "{1}{R}{G}")
        .modal(vec![
            (
                vec![TargetSpec::object(artifact_or_enchantment())],
                Effect::Destroy(Objects::Target(0)),
            ),
            (
                vec![],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(5),
                    },
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::Graveyard,
                        filter: ObjectFilter::card_in_graveyard().with_type(CardType::Land),
                        min: 0,
                        max: 1,
                        destination: CardDestination::BattlefieldTapped,
                        rest: RestDestination::Stay,
                        together: vec![],
                    },
                ]),
            ),
        ])
        .with_ability(Ability::flashback("{3}{R}{G}"))
}
