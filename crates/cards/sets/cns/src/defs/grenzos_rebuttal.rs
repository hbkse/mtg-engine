use crate::helpers::*;
use crate::ids::GRENZOS_REBUTTAL;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Grenzo's Rebuttal: Create a 4/4 red Ogre creature token. Starting with you, each player chooses an artifact, a creature, and a land from among the permanents controlled by the player to their left. Destroy each permanent chosen this way.
pub fn card() -> CardDefinition {
    // With two players, the player to each one's left is the other one.
    let choose = |ty: CardType| Effect::ChooseObjects {
        chooser: PlayerRef::ThatPlayer,
        filter: ObjectFilter::permanent()
            .with_type(ty)
            .except(ObjectFilter::permanent().controlled_by_that_player()),
        count: Amount::Fixed(1),
        add_to_chosen: true,
        per_type: false,
        up_to: false,
        together: vec![],
    };
    CardDefinition::sorcery(GRENZOS_REBUTTAL, "Grenzo's Rebuttal", "{4}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("cns", token_ids::OGRE_4_4_RED), 1),
            // A permanent of several types may be chosen for each of them.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayerStartingWithYou,
                effect: Box::new(Effect::seq(vec![
                    choose(CardType::Artifact),
                    choose(CardType::Creature),
                    choose(CardType::Land),
                ])),
            }
            .named("chosen"),
            Effect::Destroy(Objects::named("chosen")),
        ]),
    )
}
