use crate::helpers::*;
use crate::ids::EPHEMERATE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ephemerate: Exile target creature you control, then return it to the battlefield under its owner's control.
// Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of your next upkeep, you may cast this card from exile without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(EPHEMERATE, "Ephemerate", "{W}")
        .with_keywords(&[Keyword::Rebound])
        .spell(
            vec![TargetSpec::object(creatures_you_control())],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                return_under_owners_control(Objects::named("exiled")),
            ]),
        )
}
