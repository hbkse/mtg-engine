use crate::ids::ABEYANCE;
use mtg_engine_core::ability::{StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Abeyance: Until end of turn, target player can't cast instant or sorcery spells, and that player can't activate abilities that aren't mana abilities.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ABEYANCE, "Abeyance", "{1}{W}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::player_gets(
                PlayerRef::Target(0),
                StaticAbility::CantCast {
                    spells: ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Sorcery]),
                    casters: Who::You,
                },
            ),
            Effect::player_gets(
                PlayerRef::Target(0),
                StaticAbility::cant_be_activated(ObjectFilter::in_zone(FilterZone::Any))
                    .only_by(Who::You)
                    .except_mana_abilities(),
            ),
            Effect::draw(1),
        ]),
    )
}
