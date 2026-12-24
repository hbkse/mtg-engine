use crate::ids::CLOCKWORK_DROID;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Clockwork Droid: You may exert this creature as it attacks. When you do, it can't be blocked this turn and you scry 1. (An exerted creature won't untap during your next untap step. To scry 1, look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(CLOCKWORK_DROID, "Clockwork Droid", "{2}", &["Robot"], 3, 1)
        .also_type(CardType::Artifact)
        .with_ability(Ability::exert_as_it_attacks())
        // Rules 701.43d / 607.2h: the linked "when you do".
        .with_ability(
            Ability::triggered(
                Trigger::exerted_as_it_attacks(),
                vec![],
                Effect::seq(vec![
                    Effect::restrict(Objects::This, Restriction::CantBeBlocked),
                    Effect::scry(1),
                ]),
            )
            .with_text("When you do, it can't be blocked this turn and you scry 1."),
        )
}
