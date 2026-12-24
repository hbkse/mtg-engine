use crate::ids::DAMPEN_THOUGHT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Dampen Thought: Target player mills four cards.
// Splice onto Arcane {1}{U} (As you cast an Arcane spell, you may reveal this card from your hand and pay its splice cost. If you do, add this card's effects to that spell.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(DAMPEN_THOUGHT, "Dampen Thought", "{1}{U}")
        .with_subtypes(&["Arcane"])
        .with_ability(Ability::splice_onto_arcane("{1}{U}"))
        .spell(
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(4),
            },
        )
}
