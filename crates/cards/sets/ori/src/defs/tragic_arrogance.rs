use crate::helpers::*;
use crate::ids::TRAGIC_ARROGANCE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Tragic Arrogance: For each player, you choose from among the permanents that player controls an artifact, a creature, an enchantment, and a planeswalker. Then each player sacrifices all other nonland permanents they control.
pub fn card() -> CardDefinition {
    // One choice per type, all joining the chosen set: a permanent of
    // several types may be chosen for each of them (an artifact land as the
    // artifact too).
    let choose = |ty: CardType| Effect::ChooseObjects {
        chooser: PlayerRef::Controller,
        filter: ObjectFilter::permanent()
            .with_type(ty)
            .controlled_by_that_player(),
        count: Amount::Fixed(1),
        add_to_chosen: true,
        per_type: false,
        up_to: false,
        together: vec![],
    };
    CardDefinition::sorcery(TRAGIC_ARROGANCE, "Tragic Arrogance", "{3}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::seq(vec![
                    choose(CardType::Artifact),
                    choose(CardType::Creature),
                    choose(CardType::Enchantment),
                    choose(CardType::Planeswalker),
                ])),
            }
            .named("chosen"),
            Effect::sacrifice_by(
                Objects::Matching(nonland_permanent().other_than(Objects::named("chosen"))),
                PlayerRef::EachPlayer,
            ),
        ]),
    )
}
