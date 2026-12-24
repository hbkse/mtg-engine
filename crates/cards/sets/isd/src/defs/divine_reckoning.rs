use crate::ids::DIVINE_RECKONING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Divine Reckoning: Each player chooses a creature they control. Destroy the rest.
// Flashback {5}{W}{W} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DIVINE_RECKONING, "Divine Reckoning", "{2}{W}{W}")
        .with_ability(Ability::flashback("{5}{W}{W}"))
        .spell(
            vec![],
            Effect::seq(vec![
                // Rule 101.4: each player chooses one creature they control.
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::ChooseObjects {
                        chooser: PlayerRef::ThatPlayer,
                        filter: ObjectFilter::creature().controlled_by_that_player(),
                        count: Amount::Fixed(1),
                        add_to_chosen: true,
                        per_type: false,
                        up_to: false,
                        together: vec![],
                    }),
                }
                .named("chosen"),
                Effect::Destroy(Objects::Matching(
                    ObjectFilter::creature().other_than(Objects::named("chosen")),
                )),
            ]),
        )
}
