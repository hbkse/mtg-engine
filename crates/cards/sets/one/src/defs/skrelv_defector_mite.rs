use crate::helpers::*;
use crate::ids::SKRELV_DEFECTOR_MITE;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Skrelv, Defector Mite: Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
// Skrelv can't block.
// {W/P}, {T}: Choose a color. Another target creature you control gains toxic 1 and hexproof from that color until end of turn. It can't be blocked by creatures of that color this turn. ({W/P} can be paid with either {W} or 2 life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKRELV_DEFECTOR_MITE,
        "Skrelv, Defector Mite",
        "{W}",
        &["Phyrexian", "Mite"],
        1,
        1,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_ability(Ability::toxic(1))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{W/P}"), Cost::Tap],
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::seq(vec![
                Effect::ChooseColor,
                Effect::gain_ability(Objects::Target(0), Ability::toxic(1)),
                // The chosen color is fixed into the granted ability.
                Effect::gain_ability(
                    Objects::Target(0),
                    Ability::HexproofFrom(ObjectFilter::in_zone(FilterZone::Any).chosen_color()),
                ),
                Effect::restrict(
                    Objects::Target(0),
                    Restriction::CantBeBlockedBy(ObjectFilter::creature().chosen_color()),
                ),
            ]),
        )
        .with_text("{W/P}, {T}: Choose a color. Another target creature you control gains toxic 1 and hexproof from that color until end of turn. It can't be blocked by creatures of that color this turn."),
    )
}
