use crate::ids::INVISIBLE_FORCE_FIELD;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Invisible Force Field: Up to four target permanents you control gain indestructible until end of turn.
// Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of your next upkeep, you may cast this card from exile without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(INVISIBLE_FORCE_FIELD, "Invisible Force Field", "{1}{W}")
        .with_keywords(&[Keyword::Rebound])
        .spell(
            vec![
                TargetSpec::object(ObjectFilter::permanent().you_control()).up_to(Amount::Fixed(4)),
            ],
            Effect::gain_keyword(Objects::EachTarget, Keyword::Indestructible),
        )
}
