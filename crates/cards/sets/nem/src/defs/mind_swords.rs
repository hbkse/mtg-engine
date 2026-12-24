use crate::helpers::*;
use crate::ids::MIND_SWORDS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Mind Swords: If you control a Swamp, you may sacrifice a creature rather than pay this spell's mana cost.
// Each player exiles two cards from their hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MIND_SWORDS, "Mind Swords", "{1}{B}")
        // Rule 101.4: the players choose in APNAP order, then the chosen cards
        // are exiled at the same time.
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::ChooseObjects {
                        chooser: PlayerRef::ThatPlayer,
                        filter: ObjectFilter::card_in_hand().owned_by(ControllerFilter::ThatPlayer),
                        count: Amount::Fixed(2),
                        add_to_chosen: true,
                        per_type: false,
                        up_to: false,
                        together: vec![],
                    }),
                }
                .named("chosen"),
                Effect::exile(Objects::named("chosen")),
            ]),
        )
        // Rule 118.9: an alternative cost, allowed while you control a Swamp.
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::default(),
            condition: Some(you_control_one(ObjectFilter::permanent().subtype("Swamp"))),
            additional: vec![Cost::SacrificeMatching(ObjectFilter::creature())],
            spend_only_mana_from: None,
        })
}
