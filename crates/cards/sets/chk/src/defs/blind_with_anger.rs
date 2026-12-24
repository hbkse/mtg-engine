use crate::ids::BLIND_WITH_ANGER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::Supertype;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Blind with Anger: Untap target nonlegendary creature and gain control of it until end of turn. That creature gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLIND_WITH_ANGER, "Blind with Anger", "{3}{R}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().not_supertype(Supertype::Legendary),
            )],
            Effect::seq(vec![
                Effect::Untap(Objects::Target(0)),
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                },
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            ]),
        )
}
