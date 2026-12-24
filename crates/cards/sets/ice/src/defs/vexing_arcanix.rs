use crate::helpers::*;
use crate::ids::VEXING_ARCANIX;
use mtg_engine_core::ability::{Ability, Cost, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vexing Arcanix: {3}, {T}: Target player chooses a card name, then reveals the top card of their library. If that card has the chosen name, that player puts it into their hand. Otherwise, they put it into their graveyard and this artifact deals 2 damage to them.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Target(0),
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::artifact(VEXING_ARCANIX, "Vexing Arcanix", "{4}").with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::ChosenBy {
                    chooser: PlayerRef::Target(0),
                    effect: Box::new(Effect::ChooseCardName(EnterChoiceKind::CardName)),
                },
                Effect::Reveal(top()),
                Effect::If {
                    condition: Condition::Matches {
                        what: top(),
                        filter: ObjectFilter::card_in_library().chosen_name(),
                    },
                    then: Box::new(Effect::ReturnToHand(top())),
                    // Ruling: with no card in the library the effect does
                    // nothing, and no damage.
                    otherwise: Some(Box::new(Effect::when(
                        Condition::Matches {
                            what: top(),
                            filter: ObjectFilter::card_in_library(),
                        },
                        Effect::seq(vec![
                            Effect::PutIntoGraveyard(top()),
                            Effect::DealDamage {
                                from: Objects::This,
                                to: DamageTo::Players(PlayerRef::Target(0)),
                                amount: Amount::Fixed(2),
                            },
                        ]),
                    ))),
                },
            ]),
        )
        .with_text("{3}, {T}: Target player chooses a card name, then reveals the top card of their library. If that card has the chosen name, that player puts it into their hand. Otherwise, they put it into their graveyard and this artifact deals 2 damage to them."),
    )
}
