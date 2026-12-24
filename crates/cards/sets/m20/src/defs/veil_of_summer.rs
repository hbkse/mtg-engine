use crate::ids::VEIL_OF_SUMMER;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::mana::Color::{Black, Blue};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Veil of Summer: Draw a card if an opponent has cast a blue or black spell this turn. Spells you control can't be countered this turn. You and permanents you control gain hexproof from blue and from black until end of turn. (You and they can't be the targets of blue or black spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    // Rule 702.11f: "hexproof from blue and from black" is two abilities.
    let hexproof_from = [Blue, Black]
        .map(|c| Ability::HexproofFrom(ObjectFilter::in_zone(FilterZone::Any).color(c)));
    CardDefinition::instant(VEIL_OF_SUMMER, "Veil of Summer", "{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::when(
                Condition::happened_this_turn(
                    EventFilter::new(EventKind::SpellCast)
                        .by(Who::Opponent)
                        .object(ObjectFilter::spell().color(Blue).color(Black)),
                ),
                Effect::draw(1),
            ),
            Effect::grant_player_abilities(
                [Ability::Static(StaticAbility::cant_be_countered(
                    ObjectFilter::spell().you_control(),
                ))]
                .into_iter()
                .chain(
                    hexproof_from
                        .clone()
                        .map(|a| Ability::Static(StaticAbility::you_have(a))),
                )
                .collect(),
            ),
            Effect::seq(
                hexproof_from
                    .map(|a| {
                        Effect::gain_ability(
                            Objects::Matching(ObjectFilter::permanent().you_control()),
                            a,
                        )
                    })
                    .to_vec(),
            ),
        ]),
    )
}
