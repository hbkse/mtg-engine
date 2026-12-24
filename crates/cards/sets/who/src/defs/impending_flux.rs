use crate::helpers::opponents_creatures;
use crate::ids::IMPENDING_FLUX;
use mtg_engine_core::ability::{Ability, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::ObjectFilter;

// Impending Flux: Paradox — Impending Flux deals X damage to each opponent and each creature they control, where X is 1 plus the number of spells you've cast from anywhere other than your hand this turn.
// Foretell {1}{R}{R} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(IMPENDING_FLUX, "Impending Flux", "{2}{R}")
        .with_ability(Ability::foretell("{1}{R}{R}"))
        .spell(
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Several(vec![
                    DamageTo::Players(PlayerRef::EachOpponent),
                    DamageTo::Each(opponents_creatures()),
                ]),
                // It counts itself if it was cast from exile.
                amount: Amount::Plus(
                    Box::new(Amount::CountEvents {
                        event: EventFilter::cast(
                            Who::You,
                            ObjectFilter::spell().not_cast_from_hand(),
                        ),
                        window: Window::ThisTurn,
                    }),
                    1,
                ),
            },
        )
}
