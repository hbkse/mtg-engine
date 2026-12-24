use crate::helpers::*;
use crate::ids::WHIRLWIND_TECHNIQUE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Whirlwind Technique: Target player draws two cards, then discards a card.
// Airbend up to two target creatures. (To airbend a creature, exile it. While it's exiled, its owner may cast it for {2} rather than its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(WHIRLWIND_TECHNIQUE, "Whirlwind Technique", "{4}{U}{U}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![
                TargetSpec::player(),
                TargetSpec::creature().up_to(Amount::Fixed(2)),
            ],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(2),
                },
                discard_for(1, PlayerRef::Target(0)),
                // The targets that are objects.
                Effect::airbend(Objects::EachTarget),
            ]),
        )
}
