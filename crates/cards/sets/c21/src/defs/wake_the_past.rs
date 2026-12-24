use crate::ids::WAKE_THE_PAST;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
// Wake the Past: Return all artifact cards from your graveyard to the battlefield. They gain haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WAKE_THE_PAST, "Wake the Past", "{5}{R}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::put_onto_battlefield(Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Artifact)
                    .you_own(),
            ))
            .named("returned"),
            Effect::gain_keyword(Objects::named("returned"), Keyword::Haste),
        ]),
    )
}
