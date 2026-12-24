use crate::ids::METALLIC_MASTERY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Metallic Mastery: Gain control of target artifact until end of turn. Untap that artifact. It gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(METALLIC_MASTERY, "Metallic Mastery", "{2}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Artifact),
        )],
        Effect::seq(vec![
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: true,
            },
            Effect::Untap(Objects::Target(0)),
            Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
        ]),
    )
}
