use crate::helpers::*;
use crate::ids::SHOW_AND_TELL;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Show and Tell: Each player may put an artifact, creature, enchantment, or land card from their hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SHOW_AND_TELL, "Show and Tell", "{2}{U}")
        // Rule 101.4: each player chooses in turn order, then the cards enter together.
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::ChooseObjects {
                        chooser: PlayerRef::ThatPlayer,
                        filter: ObjectFilter::card_in_hand()
                            .any_type(&[
                                CardType::Artifact,
                                CardType::Creature,
                                CardType::Enchantment,
                                CardType::Land,
                            ])
                            .owned_by(ControllerFilter::ThatPlayer),
                        count: Amount::Fixed(1),
                        add_to_chosen: true,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }),
                }
                .named("chosen"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("chosen"),
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            ]),
        )
}
