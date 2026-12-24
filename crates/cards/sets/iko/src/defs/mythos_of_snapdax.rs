use crate::helpers::*;
use crate::ids::MYTHOS_OF_SNAPDAX;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;

// Mythos of Snapdax: Each player chooses an artifact, a creature, an enchantment, and a planeswalker from among the nonland permanents they control, then sacrifices the rest. If {B}{R} was spent to cast this spell, you choose the permanents for each player instead.
pub fn card() -> CardDefinition {
    // One choice per type, all joining the chosen set (a permanent of several
    // types may be chosen for each of them).
    let choose = |chooser: PlayerRef, ty: CardType| Effect::ChooseObjects {
        chooser,
        filter: nonland_permanent()
            .with_type(ty)
            .controlled_by_that_player(),
        count: Amount::Fixed(1),
        add_to_chosen: true,
        per_type: false,
        up_to: false,
        together: vec![],
    };
    let each_player_chooses = |chooser: PlayerRef| Effect::ForEachPlayer {
        players: PlayerRef::EachPlayer,
        effect: Box::new(Effect::seq(vec![
            choose(chooser, CardType::Artifact),
            choose(chooser, CardType::Creature),
            choose(chooser, CardType::Enchantment),
            choose(chooser, CardType::Planeswalker),
        ])),
    };
    CardDefinition::sorcery(MYTHOS_OF_SNAPDAX, "Mythos of Snapdax", "{2}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::if_else(
                spent_both(ManaType::Black, ManaType::Red),
                each_player_chooses(PlayerRef::Controller),
                each_player_chooses(PlayerRef::ThatPlayer),
            )
            .named("chosen"),
            Effect::sacrifice_by(
                Objects::Matching(nonland_permanent().other_than(Objects::named("chosen"))),
                PlayerRef::EachPlayer,
            ),
        ]),
    )
}
