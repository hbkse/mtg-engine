use crate::ids::XANATHAR_GUILD_KINGPIN;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Xanathar, Guild Kingpin: At the beginning of your upkeep, choose target opponent. Until end of turn, that player can't cast spells, you may look at the top card of their library any time, you may play the top card of their library, and you may spend mana as though it were mana of any color to cast spells this way.
pub fn card() -> CardDefinition {
    // "The top card of their library": the opponent chosen as it resolves.
    let theirs = || {
        ObjectFilter::card_in_library()
            .owned_by(ControllerFilter::TargetPlayer(0))
            .top_of_library()
    };
    CardDefinition::creature(
        XANATHAR_GUILD_KINGPIN,
        "Xanathar, Guild Kingpin",
        "{4}{U}{B}",
        &["Beholder"],
        5,
        6,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::grant_player_abilities_to(
                    PlayerRef::Target(0),
                    vec![Ability::Static(StaticAbility::CantCast {
                        spells: ObjectFilter::spell(),
                        casters: Who::You,
                    })],
                ),
                // Rules 401.2 / 601.3 / 305.1 / 609.4b: the card on top of
                // their library is the one that may be cast with mana of any
                // color (it's on top as its costs are paid, 601.2h).
                Effect::grant_player_abilities(vec![
                    Ability::Static(StaticAbility::MayLookAt(theirs())),
                    Ability::Static(StaticAbility::may_play(theirs())),
                    Ability::Static(StaticAbility::spend_mana_as_though(None, None).for_spells(theirs())),
                ]),
            ]),
        )
        .with_text("At the beginning of your upkeep, choose target opponent. Until end of turn, that player can't cast spells, you may look at the top card of their library any time, you may play the top card of their library, and you may spend mana as though it were mana of any color to cast spells this way."),
    )
}
