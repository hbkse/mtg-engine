use crate::helpers::*;
use crate::ids::SYMBIOTE_SPIDER_MAN;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Symbiote Spider-Man: Whenever this creature deals combat damage to a player, look at that many cards from the top of your library. Put one of them into your hand and the rest into your graveyard.
// Find New Host — {2}{U/B}, Exile this card from your graveyard: Put a +1/+1 counter on target creature you control. It gains this card's other abilities. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let combat_damage = Ability::triggered(
        Trigger::this_deals_combat_damage_to_player(),
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibraryAmount(Amount::EventAmount),
            filter: ObjectFilter::card_in_library(),
            min: 1,
            max: 1,
            destination: CardDestination::Hand,
            rest: RestDestination::Graveyard,
            together: vec![],
        },
    )
    .with_text("Whenever this creature deals combat damage to a player, look at that many cards from the top of your library. Put one of them into your hand and the rest into your graveyard.");
    CardDefinition::creature(
        SYMBIOTE_SPIDER_MAN,
        "Symbiote Spider-Man",
        "{2}{U/B}",
        &["Symbiote", "Spider", "Hero"],
        2,
        4,
    )
    .legendary()
    .with_ability(combat_damage.clone())
    .with_ability(
        Ability::Activated(ActivatedAbility {
            from_graveyard: true,
            sorcery_speed: true,
            ..ActivatedAbility::new(
                vec![mana("{2}{U/B}"), Cost::ExileThis],
                vec![TargetSpec::object(ObjectFilter::creature().you_control())],
                Effect::seq(vec![
                    plus_counter(0),
                    // "This card's other abilities": its combat damage
                    // trigger, for as long as the creature is on the
                    // battlefield (rule 611.2a: no duration given).
                    Effect::Continuous {
                        what: Objects::Target(0),
                        kind: ContinuousEffectKind::GainAbility(Box::new(combat_damage)),
                        until_end_of_turn: false,
                    },
                ]),
            )
        })
        .with_text("Find New Host — {2}{U/B}, Exile this card from your graveyard: Put a +1/+1 counter on target creature you control. It gains this card's other abilities. Activate only as a sorcery."),
    )
}
