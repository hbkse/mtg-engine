use crate::helpers::*;
use crate::ids::LION_SASH;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType, CardType::*};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Lion Sash: {W}: Exile target card from a graveyard. If it was a permanent card, put a +1/+1 counter on this permanent.
// Equipped creature gets +1/+1 for each +1/+1 counter on this Equipment.
// Reconfigure {2} ({2}: Attach to target creature you control; or unattach from a creature. Reconfigure only as a sorcery. While attached, this isn't a creature.)
pub fn card() -> CardDefinition {
    let counters = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(CounterKind::PlusOnePlusOne),
    };
    CardDefinition::creature(LION_SASH, "Lion Sash", "{1}{W}", &["Equipment", "Cat"], 1, 1)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{W}")],
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                Effect::if_else(
                    // Rule 110.4: a permanent card.
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::in_zone(FilterZone::Any).any_type(&[
                            Artifact,
                            Creature,
                            Enchantment,
                            Land,
                            Planeswalker,
                            Battle,
                        ]),
                    },
                    Effect::seq(vec![
                        Effect::exile(Objects::Target(0)),
                        Effect::plus_one_counters_on_self(1),
                    ]),
                    Effect::exile(Objects::Target(0)),
                ),
            )
            .with_text("{W}: Exile target card from a graveyard. If it was a permanent card, put a +1/+1 counter on this permanent."),
        )
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: counters(),
            toughness: counters(),
        }))
        .with_reconfigure("{2}")
}
