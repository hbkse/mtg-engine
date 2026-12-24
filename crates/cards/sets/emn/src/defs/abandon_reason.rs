use crate::ids::ABANDON_REASON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Abandon Reason: Up to two target creatures each get +1/+0 and gain first strike until end of turn. (They deal combat damage before creatures without first strike.)
// Madness {1}{R} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ABANDON_REASON, "Abandon Reason", "{2}{R}")
        .with_ability(Ability::madness("{1}{R}"))
        .spell(
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::EachTarget,
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(0),
                },
                Effect::gain_keyword(Objects::EachTarget, Keyword::FirstStrike),
            ]),
        )
}
