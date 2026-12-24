use crate::ids::SPELLTWINE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Spelltwine: Exile target instant or sorcery card from your graveyard and target instant or sorcery card from an opponent's graveyard. Copy those cards. Cast the copies if able without paying their mana costs. Exile Spelltwine.
pub fn card() -> CardDefinition {
    let spell_card =
        || ObjectFilter::card_in_graveyard().any_type(&[CardType::Instant, CardType::Sorcery]);
    CardDefinition::sorcery(SPELLTWINE, "Spelltwine", "{5}{U}").spell(
        vec![
            TargetSpec::object(spell_card().you_own()),
            TargetSpec::object(spell_card().owned_by(ControllerFilter::Opponent)),
        ],
        Effect::seq(vec![
            Effect::exile(Objects::EachTarget).named("exiled"),
            // Rules 707.12 / 608.2g.
            Effect::CastCopiesIfAble {
                what: Objects::named("exiled"),
                free: true,
            },
            Effect::exile(Objects::This),
        ]),
    )
}
