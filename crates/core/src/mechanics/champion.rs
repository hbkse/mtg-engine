//! Champion (keyword ability 702.72).
//!
//! Rule 702.72a: "Champion an [object]" means "When this permanent enters,
//! sacrifice it unless you exile another [object] you control" and "When
//! this permanent leaves the battlefield, return the exiled card to the
//! battlefield under its owner's control." 702.72b: the two abilities are
//! linked (607.2k). 702.72c: a permanent is "championed" by another permanent
//! if the latter exiles the former as the direct result of a champion
//! ability.
//!
//! How it's built: `CardDefinition::champion` adds the two triggered
//! abilities. The enters trigger has its controller choose up to one other
//! matching permanent they control (choosing none is choosing to
//! sacrifice), exiles it with the source (`Effect::ExileWithSource`, the
//! link of 607.2a: only the permanent as it is now remembers the card, so a
//! champion that already left the battlefield exiles it for good), records
//! `GameEvent::Championed` (`Effect::Championed`, [`Trigger::championed`]),
//! and sacrifices the champion if nothing was exiled. The leaves trigger
//! returns `Objects::ExiledWithThis` under its owner's control.

use crate::ability::{Ability, Trigger};
use crate::card::CardDefinition;
use crate::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use crate::event::{EventFilter, EventKind};
use crate::target::ObjectFilter;

impl CardDefinition {
    /// "Champion a(n) [noun]" (rule 702.72a): `filter` is what may be
    /// championed (another one you control: `.you_control().other()` is
    /// added), `noun` its words as printed ("creature", "Faerie",
    /// "Rogue or Elemental"), with its article ("a creature", "an Elf").
    pub fn champion(self, filter: ObjectFilter, noun: &str) -> Self {
        let mut choose =
            Effect::choose_objects(PlayerRef::Controller, filter.you_control().other(), 1);
        if let Effect::ChooseObjects { up_to, .. } = &mut choose {
            *up_to = true;
        }
        let enters = Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::seq(vec![
                choose.named("chosen"),
                Effect::ExileWithSource(Objects::named("chosen")).named("exiled"),
                Effect::Championed(Objects::named("exiled")),
                Effect::when(
                    Condition::Not(Box::new(Condition::AmountAtLeast {
                        amount: Amount::named("exiled"),
                        n: 1,
                    })),
                    Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
                ),
            ]),
        )
        .with_text(&format!(
            "Champion {noun} (When this enters, sacrifice it unless you exile another {} you control.)",
            noun.split_once(' ').map_or(noun, |(_, n)| n)
        ));
        let leaves = Ability::triggered(
            Trigger::leaves_battlefield(ObjectFilter::attached_self()),
            vec![],
            Effect::PutOntoBattlefield {
                what: Objects::ExiledWithThis,
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
        .with_text(&format!(
            "Champion {noun} (When this leaves the battlefield, that card returns to the battlefield.)"
        ));
        self.with_ability(enters).with_ability(leaves)
    }
}

impl Trigger {
    /// "When [filter] is championed with this [permanent]" (rule 702.72c):
    /// `Objects::Triggering` is the championed card, as it is in exile.
    pub fn championed(what: ObjectFilter) -> Trigger {
        Trigger::On(
            EventFilter::new(EventKind::Championed)
                .object(what)
                .source(ObjectFilter::attached_self()),
        )
    }
}
