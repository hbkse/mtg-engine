use crate::helpers::*;
use crate::ids::FANG_SKULKIN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fang Skulkin: {2}: Target black creature gains wither until end of turn. (It deals damage to creatures in the form of -1/-1 counters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(FANG_SKULKIN, "Fang Skulkin", "{2}", &["Scarecrow"], 2, 1)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{2}")],
                vec![TargetSpec::object(
                    ObjectFilter::creature().color(Color::Black),
                )],
                Effect::gain_keyword(Objects::Target(0), Keyword::Wither),
            )
            .with_text("{2}: Target black creature gains wither until end of turn."),
        )
}
