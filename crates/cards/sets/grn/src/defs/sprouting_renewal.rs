use crate::helpers::*;
use crate::ids::SPROUTING_RENEWAL;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::Convoke;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sprouting Renewal: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Choose one —
// • Create a 2/2 green and white Elf Knight creature token with vigilance.
// • Destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SPROUTING_RENEWAL, "Sprouting Renewal", "{2}{G}")
        .with_keywords(&[Convoke])
        .modal_choose(
            1,
            false,
            vec![
                (
                    vec![],
                    Effect::create_tokens(token("grn", token_ids::ELF_KNIGHT), 1),
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent()
                            .any_type(&[CardType::Artifact, CardType::Enchantment]),
                    )],
                    Effect::Destroy(Objects::Target(0)),
                ),
            ],
        )
}
