use crate::helpers::*;
use crate::ids::SUNGOLD_SENTINEL;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Sungold Sentinel: Whenever this creature enters or attacks, exile up to one target card from a graveyard.
// Coven — {1}{W}: Choose a color. This creature gains hexproof from that color until end of turn and can't be blocked by creatures of that color this turn. Activate only if you control three or more creatures with different powers.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUNGOLD_SENTINEL,
        "Sungold Sentinel",
        "{1}{W}",
        &["Human", "Soldier"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard()).optional()],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("Whenever this creature enters or attacks, exile up to one target card from a graveyard."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(coven()),
            ..ActivatedAbility::new(
                vec![mana("{1}{W}")],
                vec![],
                Effect::seq(vec![
                    Effect::ChooseColor,
                    // The chosen color is fixed into the granted ability.
                    Effect::gain_ability(
                        Objects::This,
                        Ability::HexproofFrom(
                            ObjectFilter::in_zone(FilterZone::Any).chosen_color(),
                        ),
                    ),
                    Effect::restrict(
                        Objects::This,
                        Restriction::CantBeBlockedBy(ObjectFilter::creature().chosen_color()),
                    ),
                ]),
            )
        })
        .with_text("Coven — {1}{W}: Choose a color. This creature gains hexproof from that color until end of turn and can't be blocked by creatures of that color this turn. Activate only if you control three or more creatures with different powers."),
    )
}
