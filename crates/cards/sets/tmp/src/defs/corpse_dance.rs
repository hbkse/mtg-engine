use crate::helpers::*;
use crate::ids::CORPSE_DANCE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Corpse Dance: Buyback {2} (You may pay an additional {2} as you cast this spell. If you do, put this card into your hand as it resolves.)
// Return the top creature card of your graveyard to the battlefield. That creature gains haste until end of turn. Exile it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CORPSE_DANCE, "Corpse Dance", "{2}{B}")
        .with_ability(Ability::buyback("{2}"))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::put_onto_battlefield(Objects::Matching(
                    ObjectFilter::top_creature_card_of_your_graveyard(),
                ))
                .named("returned"),
                Effect::gain_keyword(Objects::named("returned"), Keyword::Haste),
                at_next_end_step(Effect::exile(Objects::named("returned"))),
            ]),
        )
}
