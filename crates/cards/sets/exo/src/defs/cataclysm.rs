use crate::helpers::*;
use crate::ids::CATACLYSM;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Cataclysm: Each player chooses from among the permanents they control an artifact, a creature, an enchantment, and a land, then sacrifices the rest.
pub fn card() -> CardDefinition {
    let choose = |ty: CardType| Effect::ChooseObjects {
        chooser: PlayerRef::ThatPlayer,
        filter: ObjectFilter::permanent()
            .with_type(ty)
            .controlled_by_that_player(),
        count: Amount::Fixed(1),
        add_to_chosen: true,
        per_type: false,
        up_to: false,
        together: vec![],
    };
    CardDefinition::sorcery(CATACLYSM, "Cataclysm", "{2}{W}{W}")
        // One choice per type, all joining the chosen set (a permanent of several types
        // may be chosen for each of them).
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::seq(vec![
                        choose(CardType::Artifact),
                        choose(CardType::Creature),
                        choose(CardType::Enchantment),
                        choose(CardType::Land),
                    ])),
                }
                .named("chosen"),
                Effect::sacrifice_by(
                    Objects::Matching(
                        ObjectFilter::permanent().other_than(Objects::named("chosen")),
                    ),
                    PlayerRef::EachPlayer,
                ),
            ]),
        )
}
