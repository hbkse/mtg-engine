use crate::ids::AUDITORE_AMBUSH;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Auditore Ambush: Choose one or both —
// • Return target creature to its owner's hand.
// • Target player searches their library and/or graveyard for a card named Ezio, Blade of Vengeance, reveals it, and puts it into their hand. If they search their library this way, they shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AUDITORE_AMBUSH, "Auditore Ambush", "{2}{U}{B}")
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![TargetSpec::creature()],
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::player()],
                    // That player chooses what they search (rule 608.2d).
                    Effect::ForEachPlayer {
                        players: PlayerRef::Target(0),
                        effect: Box::new(Effect::search_and_or(
                            vec![
                                CardSource::LibraryOf(PlayerRef::ThatPlayer),
                                CardSource::GraveyardOf(PlayerRef::ThatPlayer),
                            ],
                            |from| Effect::ChooseCards {
                                chooser: PlayerRef::ThatPlayer,
                                from,
                                filter: ObjectFilter::in_zone(FilterZone::Any)
                                    .named("Ezio, Blade of Vengeance"),
                                min: 0,
                                max: 1,
                                destination: CardDestination::Hand,
                                rest: RestDestination::ShuffleLibrary,
                                together: vec![],
                            },
                        )),
                    },
                ),
            ],
        )
        .choosing_at_least(1)
}
