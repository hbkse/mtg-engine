use crate::helpers::*;
use crate::ids::MARSHALING_CRY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Marshaling Cry: Creatures you control get +1/+1 and gain vigilance until end of turn.
// Cycling {2} ({2}, Discard this card: Draw a card.)
// Flashback {3}{W} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MARSHALING_CRY, "Marshaling Cry", "{1}{W}{W}")
        .with_ability(Ability::cycling("{2}"))
        .with_ability(Ability::flashback("{3}{W}"))
        .spell(
            vec![],
            // Rule 611.2c: the creatures you control as it resolves.
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::Matching(creatures_you_control()),
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(1),
                },
                Effect::gain_keyword(
                    Objects::Matching(creatures_you_control()),
                    Keyword::Vigilance,
                ),
            ]),
        )
}
