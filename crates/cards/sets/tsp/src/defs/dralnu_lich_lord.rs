use crate::helpers::*;
use crate::ids::DRALNU_LICH_LORD;
use mtg_engine_core::ability::{Ability, Cost, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Dralnu, Lich Lord: If damage would be dealt to Dralnu, sacrifice that many permanents instead.
// {T}: Target instant or sorcery card in your graveyard gains flashback until end of turn. The flashback cost is equal to its mana cost. (You may cast that card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRALNU_LICH_LORD,
        "Dralnu, Lich Lord",
        "{3}{U}{B}",
        &["Zombie", "Wizard"],
        3,
        3,
    )
    .legendary()
    // Rules 614.1a / 701.21a: no damage is dealt; Dralnu's controller
    // chooses that many permanents they control (Dralnu among them) and
    // sacrifices them, all of them if they control no more.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::DamageDealt {
            source: ObjectFilter::in_zone(FilterZone::Any),
            opponents_only: false,
            combat: None,
            to: Some(ObjectFilter::attached_self()),
            to_player: None,
        },
        instead: Instead::Effect(Box::new(Effect::PlayerSacrifices {
            player: PlayerRef::Controller,
            filter: ObjectFilter::permanent(),
            count: Amount::EventAmount,
        })),
    }))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
            Effect::GainFlashbackForManaCost {
                what: Objects::Target(0),
            },
        )
        .with_text("{T}: Target instant or sorcery card in your graveyard gains flashback until end of turn. The flashback cost is equal to its mana cost."),
    )
}
