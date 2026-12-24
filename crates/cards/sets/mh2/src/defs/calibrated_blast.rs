use crate::ids::CALIBRATED_BLAST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, Condition, DamageTo, Effect, LibraryPosition, Objects, PlayerRef,
    Quantity, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Calibrated Blast: Reveal cards from the top of your library until you reveal a nonland card. Put the revealed cards on the bottom of your library in a random order. When you reveal a nonland card this way, Calibrated Blast deals damage equal to that card's mana value to any target.
// Flashback {3}{R}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(CALIBRATED_BLAST, "Calibrated Blast", "{2}{R}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::RevealUntil {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_library().not_type(CardType::Land),
                    destination: CardDestination::Stay,
                    rest: RestDestination::Stay,
                    count: None,
                    choose: None,
                }
                .named("nonland"),
                // Its mana value as it was revealed (608.2h).
                Effect::SetX(Amount::Quantity {
                    of: Objects::named("nonland"),
                    what: Quantity::ManaValue,
                }),
                // The nonland card with the others (ruling).
                Effect::PutIntoLibrary {
                    what: Objects::named("all revealed"),
                    position: LibraryPosition::BottomInRandomOrder,
                },
                // Rule 603.12: the target is chosen once the card is known
                // (ruling); no nonland card, no trigger.
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("nonland"),
                        filter: ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Land),
                    },
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::any_target()],
                        effect: Box::new(Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Target(0),
                            amount: Amount::X,
                        }),
                    },
                ),
            ]),
        )
        .with_ability(Ability::flashback("{3}{R}{R}"))
}
