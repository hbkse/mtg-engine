use crate::ids::WHIM_OF_VOLRATH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Whim of Volrath: Buyback {2} (You may pay an additional {2} as you cast this spell. If you do, put this card into your hand as it resolves.)
// Change the text of target permanent by replacing all instances of one color word with another or one basic land type with another until end of turn. (For example, you may change "nonred creature" to "nongreen creature" or "plainswalk" to "swampwalk.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(WHIM_OF_VOLRATH, "Whim of Volrath", "{U}")
        .with_ability(Ability::buyback("{2}"))
        .spell(
            vec![TargetSpec::permanent()],
            Effect::change_text_until_end_of_turn(Objects::Target(0), None),
        )
}
