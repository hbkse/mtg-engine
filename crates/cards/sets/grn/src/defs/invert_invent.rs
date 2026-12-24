use crate::ids::INVERT_INVENT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Invert // Invent
// Invert ({U/R}, Instant): Switch the power and toughness of each of up to two target creatures until end of turn.
// Invent ({4}{U}{R}, Instant): Search your library for an instant card and/or a sorcery card, reveal them, put them into your hand, then shuffle.
pub fn card() -> CardDefinition {
    let id = INVERT_INVENT;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Invert", "{U/R}").spell(
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::until_end_of_turn(
                Objects::EachTarget,
                ContinuousEffectKind::SwitchPowerToughness,
            ),
        ),
        CardDefinition::instant(id, "Invent", "{4}{U}{R}").spell(
            vec![],
            // Rule 701.23h: one search for an instant and/or a sorcery.
            Effect::search_library_for_each(
                vec![
                    ObjectFilter::card_in_library().with_type(CardType::Instant),
                    ObjectFilter::card_in_library().with_type(CardType::Sorcery),
                ],
                CardDestination::Hand,
            ),
        ),
    )
}
